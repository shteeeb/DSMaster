//! Localization engine powered by Project Fluent (`.ftl`), with embedded locale bundles
//! and lock-free runtime language switching across GPUI, native tray, and toast threads.

use std::sync::{Arc, LazyLock};

use arc_swap::ArcSwap;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use gpui::SharedString;
use unic_langid::LanguageIdentifier;

/// Supported bundled languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    EnUs,
    Tr,
}

impl Locale {
    pub const ALL: [Self; 2] = [Self::EnUs, Self::Tr];

    /// Canonical BCP-47 identifier persisted in `AppConfig::language`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::Tr => "tr",
        }
    }

    /// Native autonym displayed in the language picker so users can always recognize it.
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::EnUs => "English",
            Self::Tr => "Türkçe",
        }
    }

    /// Matches a BCP-47 tag or POSIX locale string (e.g. `"tr"`, `"tr-TR"`, `"tr_TR.UTF-8"`).
    pub fn from_code(raw: &str) -> Option<Self> {
        let normalized = raw
            .trim()
            .split('.')
            .next()
            .unwrap_or("")
            .replace('_', "-")
            .to_ascii_lowercase();
        if normalized == "tr" || normalized.starts_with("tr-") {
            Some(Self::Tr)
        } else if normalized == "en" || normalized.starts_with("en-") {
            Some(Self::EnUs)
        } else {
            None
        }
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

const EN_US_FILES: &[(&str, &str)] = &[
    ("common.ftl", include_str!("../locales/en-US/common.ftl")),
    ("sidebar.ftl", include_str!("../locales/en-US/sidebar.ftl")),
    ("controller.ftl", include_str!("../locales/en-US/controller.ftl")),
    ("profiles.ftl", include_str!("../locales/en-US/profiles.ftl")),
    ("settings.ftl", include_str!("../locales/en-US/settings.ftl")),
    ("tray.ftl", include_str!("../locales/en-US/tray.ftl")),
];

const TR_FILES: &[(&str, &str)] = &[
    ("common.ftl", include_str!("../locales/tr/common.ftl")),
    ("sidebar.ftl", include_str!("../locales/tr/sidebar.ftl")),
    ("controller.ftl", include_str!("../locales/tr/controller.ftl")),
    ("profiles.ftl", include_str!("../locales/tr/profiles.ftl")),
    ("settings.ftl", include_str!("../locales/tr/settings.ftl")),
    ("tray.ftl", include_str!("../locales/tr/tray.ftl")),
];

fn files_for(locale: Locale) -> &'static [(&'static str, &'static str)] {
    match locale {
        Locale::EnUs => EN_US_FILES,
        Locale::Tr => TR_FILES,
    }
}

fn build_bundle(locale: Locale) -> FluentBundle<FluentResource> {
    let langid: LanguageIdentifier = locale
        .code()
        .parse()
        .expect("bundled locale code must be a valid BCP-47 identifier");
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    // Disable invisible Unicode BiDi isolation marks (\u{2068}/\u{2069}) around interpolated
    // arguments so monospace labels, Win32/D-Bus tray menus, and 127-char tooltips render cleanly.
    bundle.set_use_isolating(false);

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

    fn extract_message_ids(files: &[(&str, &str)]) -> BTreeSet<String> {
        let mut ids = BTreeSet::new();
        for (name, src) in files {
            let _res = FluentResource::try_new((*src).to_owned())
                .unwrap_or_else(|(_, errs)| panic!("Fluent parse error in {name}: {errs:?}"));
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
                            "Duplicate Fluent message id `{id}` in {name}"
                        );
                    }
                }
            }
        }
        ids
    }

    #[test]
    fn all_bundled_ftl_files_parse_cleanly_and_match_keys() {
        let en_ids = extract_message_ids(EN_US_FILES);
        let tr_ids = extract_message_ids(TR_FILES);

        let missing_in_tr: Vec<_> = en_ids.difference(&tr_ids).collect();
        let extra_in_tr: Vec<_> = tr_ids.difference(&en_ids).collect();
        assert!(
            missing_in_tr.is_empty(),
            "Keys present in en-US but missing in tr: {missing_in_tr:?}"
        );
        assert!(
            extra_in_tr.is_empty(),
            "Keys present in tr but missing in en-US: {extra_in_tr:?}"
        );
    }

    #[test]
    fn locale_from_code_matches_common_formats() {
        assert_eq!(Locale::from_code("en"), Some(Locale::EnUs));
        assert_eq!(Locale::from_code("en-US"), Some(Locale::EnUs));
        assert_eq!(Locale::from_code("en_GB.UTF-8"), Some(Locale::EnUs));
        assert_eq!(Locale::from_code("tr"), Some(Locale::Tr));
        assert_eq!(Locale::from_code("tr-TR"), Some(Locale::Tr));
        assert_eq!(Locale::from_code("tr_TR.UTF-8"), Some(Locale::Tr));
        assert_eq!(Locale::from_code("fr-FR"), None);
    }

    #[test]
    fn catalogs_format_basic_keys() {
        let en = Catalog::new(Locale::EnUs);
        assert_eq!(en.format("settings-language-title", None), "Language");
        let tr = Catalog::new(Locale::Tr);
        assert_eq!(tr.format("settings-language-title", None), "Dil");
    }
}
