//! Localization engine powered by Project Fluent (`.ftl`), with embedded locale bundles
//! and lock-free runtime language switching across GPUI, native tray, and toast threads.

use std::sync::{Arc, LazyLock};

use arc_swap::ArcSwap;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use gpui::SharedString;
use unic_langid::LanguageIdentifier;

macro_rules! bundled_locales {
    ($($variant:ident => ($code:literal, $native_name:literal)),+ $(,)?) => {
        /// Supported bundled languages.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Locale {
            $($variant,)+
        }

        impl Locale {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// Canonical BCP-47 identifier persisted in `AppConfig::language`.
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                }
            }

            /// Language name as it appears in the picker.
            pub const fn native_name(self) -> &'static str {
                match self {
                    $(Self::$variant => $native_name,)+
                }
            }
        }

        fn files_for(locale: Locale) -> &'static [(&'static str, &'static str)] {
            match locale {
                $(Locale::$variant => locale_files!($code;
                    "common.ftl", "controller.ftl", "profiles.ftl", "settings.ftl",
                    "sidebar.ftl", "tray.ftl"
                ),)+
            }
        }
    };
}

macro_rules! locale_files {
    ($dir:literal; $($file:literal),+ $(,)?) => {
        &[$(($file, include_str!(concat!("../locales/", $dir, "/", $file))),)+]
    };
}

bundled_locales! {
    EnUs => ("en-US", "English"),
    Az => ("az", "Azərbaycanca"),
    De => ("de", "Deutsch"),
    Es => ("es", "Español"),
    Fr => ("fr", "Français"),
    It => ("it", "Italiano"),
    Ms => ("ms", "Bahasa Melayu"),
    Pt => ("pt", "Português"),
    Tr => ("tr", "Türkçe"),
    Vi => ("vi", "Tiếng Việt"),
    El => ("el", "Ελληνικά"),
    Ru => ("ru", "Русский"),
    He => ("he", "עברית"),
    Ar => ("ar", "العربية"),
    Ur => ("ur", "اردو"),
    Fa => ("fa", "فارسی"),
    Hi => ("hi", "हिन्दी"),
    Bn => ("bn", "বাংলা"),
    Ja => ("ja", "日本語"),
    Ko => ("ko", "한국어"),
    ZhHans => ("zh-Hans", "简体中文"),
    ZhHant => ("zh-Hant", "繁體中文"),
}

impl Locale {
    /// Matches a BCP-47 tag or POSIX locale (e.g. `"fr-CA"`, `"fr_CA.UTF-8"`).
    pub fn from_code(raw: &str) -> Option<Self> {
        let tag: LanguageIdentifier = raw
            .trim()
            .split(['.', '@'])
            .next()?
            .replace('_', "-")
            .parse()
            .ok()?;

        match tag.language.as_str() {
            "zh" => {
                let traditional = match tag.script.as_ref().map(|script| script.as_str()) {
                    Some("Hant") => true,
                    Some("Hans") => false,
                    _ => matches!(
                        tag.region.as_ref().map(|region| region.as_str()),
                        Some("TW" | "HK" | "MO")
                    ),
                };
                Some(if traditional {
                    Self::ZhHant
                } else {
                    Self::ZhHans
                })
            }
            // Some systems still return the legacy Hebrew language code.
            "iw" => Some(Self::He),
            language => Self::ALL
                .iter()
                .copied()
                .find(|locale| locale.code().split('-').next() == Some(language)),
        }
    }

    const fn is_rtl(self) -> bool {
        matches!(self, Self::Ar | Self::Fa | Self::He | Self::Ur)
    }
}

/// Operating system selector value injected into Fluent messages that use `$os`.
pub const fn current_os() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// Detects the OS display language, falling back to `Locale::EnUs`.
pub fn detect_system_locale() -> Locale {
    sys_locale::get_locale()
        .as_deref()
        .and_then(Locale::from_code)
        .unwrap_or(Locale::EnUs)
}

/// Resolves an optional user preference (`None` = system default) to a concrete [`Locale`].
pub fn resolve_locale(configured: Option<&str>) -> Locale {
    configured
        .and_then(Locale::from_code)
        .unwrap_or_else(detect_system_locale)
}

fn build_bundle(locale: Locale) -> FluentBundle<FluentResource> {
    let langid: LanguageIdentifier = locale
        .code()
        .parse()
        .expect("bundled locale code must be a valid BCP-47 identifier");
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    // Keep interpolated text, such as Latin controller names, separate from RTL text.
    bundle.set_use_isolating(locale.is_rtl());

    for (file_name, src) in files_for(locale) {
        let resource = match FluentResource::try_new((*src).to_owned()) {
            Ok(res) => res,
            Err((res, errs)) => {
                tracing::error!(
                    locale = locale.code(),
                    file = file_name,
                    ?errs,
                    "Fluent syntax errors in bundled resource"
                );
                res
            }
        };
        if let Err(errs) = bundle.add_resource(resource) {
            tracing::error!(
                locale = locale.code(),
                file = file_name,
                ?errs,
                "Fluent resource conflicts while adding bundle"
            );
        }
    }

    bundle
}

struct Catalog {
    locale: Locale,
    active: FluentBundle<FluentResource>,
    fallback: FluentBundle<FluentResource>,
}

impl Catalog {
    fn new(locale: Locale) -> Self {
        Self {
            locale,
            active: build_bundle(locale),
            fallback: build_bundle(Locale::EnUs),
        }
    }

    fn format(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        if let Some(out) = Self::format_in(&self.active, id, args) {
            return out;
        }
        if self.locale != Locale::EnUs
            && let Some(out) = Self::format_in(&self.fallback, id, args)
        {
            return out;
        }
        #[cfg(debug_assertions)]
        tracing::warn!(locale = self.locale.code(), key = id, "missing i18n key");
        id.to_owned()
    }

    fn format_in(
        bundle: &FluentBundle<FluentResource>,
        id: &str,
        args: Option<&FluentArgs<'_>>,
    ) -> Option<String> {
        let msg = bundle.get_message(id)?;
        let pattern = msg.value()?;
        let mut errors = Vec::new();
        let value = bundle.format_pattern(pattern, args, &mut errors);
        if !errors.is_empty() {
            #[cfg(debug_assertions)]
            tracing::warn!(key = id, ?errors, "Fluent formatting errors");
        }
        Some(value.into_owned())
    }
}

static ACTIVE_CATALOG: LazyLock<ArcSwap<Catalog>> =
    LazyLock::new(|| ArcSwap::from_pointee(Catalog::new(Locale::EnUs)));

/// Initializes the active locale from `AppConfig::language` (`None` = system default).
pub fn init(configured: Option<&str>) {
    set_language(configured);
}

/// Switches the active locale immediately.
pub fn set_language(configured: Option<&str>) {
    let resolved = resolve_locale(configured);
    let current = ACTIVE_CATALOG.load();
    if current.locale == resolved {
        return;
    }
    ACTIVE_CATALOG.store(Arc::new(Catalog::new(resolved)));
}

/// Returns the currently active resolved [`Locale`].
pub fn current_locale() -> Locale {
    ACTIVE_CATALOG.load().locale
}

/// Looks up a localized message as a `String`.
pub fn t_str(id: &str) -> String {
    ACTIVE_CATALOG.load().format(id, None)
}

/// Looks up a localized message as a GPUI [`SharedString`].
pub fn t(id: &str) -> SharedString {
    SharedString::from(t_str(id))
}

/// Looks up a localized message with named Fluent arguments as a `String`.
pub fn t_args_str(id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let mut fluent_args = FluentArgs::with_capacity(args.len());
    for (k, v) in args {
        fluent_args.set(*k, v.clone());
    }
    ACTIVE_CATALOG.load().format(id, Some(&fluent_args))
}

/// Looks up a localized message with named Fluent arguments as a GPUI [`SharedString`].
pub fn t_args(id: &str, args: &[(&str, FluentValue<'_>)]) -> SharedString {
    SharedString::from(t_args_str(id, args))
}

/// Looks up an OS-aware localized message (`$os` selector) as a `String`.
pub fn t_os_str(id: &str) -> String {
    let mut fluent_args = FluentArgs::with_capacity(1);
    fluent_args.set("os", current_os());
    ACTIVE_CATALOG.load().format(id, Some(&fluent_args))
}

/// Looks up an OS-aware localized message (`$os` selector) as a GPUI [`SharedString`].
pub fn t_os(id: &str) -> SharedString {
    SharedString::from(t_os_str(id))
}

/// Looks up an OS-aware localized message with additional named arguments as a `String`.
pub fn t_os_args_str(id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let mut fluent_args = FluentArgs::with_capacity(args.len() + 1);
    fluent_args.set("os", current_os());
    for (k, v) in args {
        fluent_args.set(*k, v.clone());
    }
    ACTIVE_CATALOG.load().format(id, Some(&fluent_args))
}

/// Looks up an OS-aware localized message with additional named arguments as a GPUI [`SharedString`].
#[allow(dead_code)]
pub fn t_os_args(id: &str, args: &[(&str, FluentValue<'_>)]) -> SharedString {
    SharedString::from(t_os_args_str(id, args))
}

#[cfg(test)]
pub(crate) fn format_en_for_os(id: &str, os: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let catalog = Catalog::new(Locale::EnUs);
    let mut fluent_args = FluentArgs::with_capacity(args.len() + 1);
    fluent_args.set("os", os);
    for (k, v) in args {
        fluent_args.set(*k, v.clone());
    }
    catalog.format(id, Some(&fluent_args))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use fluent_bundle::FluentResource;

    use super::*;

    fn extract_message_ids(locale: Locale) -> BTreeSet<String> {
        let mut ids = BTreeSet::new();
        for (name, src) in files_for(locale) {
            let _res = FluentResource::try_new((*src).to_owned())
                .unwrap_or_else(|(_, errs)| panic!("{}/{name}: {errs:?}", locale.code()));
            for line in src.lines() {
                if line.starts_with(|c: char| c.is_ascii_alphabetic())
                    && let Some((lhs, _)) = line.split_once('=')
                {
                    let id = lhs.trim();
                    if !id.is_empty()
                        && id
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    {
                        assert!(
                            ids.insert(id.to_owned()),
                            "Duplicate Fluent message id `{id}` in {}/{name}",
                            locale.code()
                        );
                    }
                }
            }
        }
        ids
    }

    #[test]
    fn all_bundled_ftl_files_parse_cleanly_and_match_keys() {
        let en_ids = extract_message_ids(Locale::EnUs);
        for &locale in Locale::ALL {
            if locale == Locale::EnUs {
                continue;
            }
            let ids = extract_message_ids(locale);
            let missing: Vec<_> = en_ids.difference(&ids).collect();
            let extra: Vec<_> = ids.difference(&en_ids).collect();
            assert!(
                missing.is_empty() && extra.is_empty(),
                "{} differs from en-US: missing {missing:?}, extra {extra:?}",
                locale.code()
            );
        }
    }

    #[test]
    fn locale_from_code_matches_common_formats() {
        for &locale in Locale::ALL {
            assert_eq!(Locale::from_code(locale.code()), Some(locale));
        }
        assert_eq!(Locale::from_code("en"), Some(Locale::EnUs));
        assert_eq!(Locale::from_code("en_GB.UTF-8"), Some(Locale::EnUs));
        assert_eq!(Locale::from_code("tr-TR"), Some(Locale::Tr));
        assert_eq!(Locale::from_code("tr_TR.UTF-8"), Some(Locale::Tr));
        assert_eq!(Locale::from_code("es-419"), Some(Locale::Es));
        assert_eq!(Locale::from_code(" es_MX.UTF-8 "), Some(Locale::Es));
        assert_eq!(Locale::from_code("FR-ca"), Some(Locale::Fr));
        assert_eq!(Locale::from_code("fr_FR@euro"), Some(Locale::Fr));
        assert_eq!(Locale::from_code("iw_IL"), Some(Locale::He));
        assert_eq!(Locale::from_code("pt-BR"), Some(Locale::Pt));
        assert_eq!(Locale::from_code("id-ID"), None);
    }

    #[test]
    fn chinese_locale_uses_the_script_before_the_region() {
        for (tag, locale) in [
            ("zh", Locale::ZhHans),
            ("zh_CN.UTF-8", Locale::ZhHans),
            ("zh-SG", Locale::ZhHans),
            ("zh_TW.UTF-8", Locale::ZhHant),
            ("zh-HK", Locale::ZhHant),
            ("zh-MO", Locale::ZhHant),
            ("zh-Hant-CN", Locale::ZhHant),
            ("zh-Hans-TW", Locale::ZhHans),
        ] {
            assert_eq!(Locale::from_code(tag), Some(locale), "{tag}");
        }
    }

    #[test]
    fn catalogs_format_basic_keys() {
        for (locale, title) in [
            (Locale::EnUs, "Language"),
            (Locale::Es, "Idioma"),
            (Locale::Fr, "Langue"),
            (Locale::Tr, "Dil"),
        ] {
            assert_eq!(
                Catalog::new(locale).format("settings-language-title", None),
                title
            );
        }
    }

    #[test]
    fn localized_catalogs_format_platform_variants() {
        let catalog = Catalog::new(Locale::Ja);
        let mut args = FluentArgs::new();
        for (os, expected) in [
            ("windows", "インストール"),
            ("macos", "システム設定を開く"),
            ("linux", "権限を設定"),
        ] {
            args.set("os", os);
            assert_eq!(
                catalog.format("platform-driver-install-button", Some(&args)),
                expected
            );
        }
    }

    #[test]
    fn partial_catalogs_use_english_for_missing_messages() {
        let catalog = Catalog {
            locale: Locale::Ja,
            active: FluentBundle::new_concurrent(vec!["ja".parse().unwrap()]),
            fallback: build_bundle(Locale::EnUs),
        };
        assert_eq!(
            catalog.format("enum-trigger-desc-off", None),
            "No motorized resistance"
        );
    }

    #[test]
    fn rtl_catalogs_isolate_inserted_controller_names() {
        let mut args = FluentArgs::new();
        args.set("model", "DualSense");
        for locale in [Locale::Ar, Locale::Fa, Locale::He, Locale::Ur] {
            let title = Catalog::new(locale).format("toast-connected", Some(&args));
            assert!(title.contains("\u{2068}DualSense\u{2069}"), "{title}");
        }
    }
}
