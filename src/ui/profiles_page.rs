//! Profiles page: the profile list on the left, the selected profile on the right with the
//! games that switch to it. Games are picked from running apps, recently focused apps, or a
//! file browser.

use std::sync::Arc;

use gpui::{
    AnyElement, ClipboardItem, Context, Div, FontWeight, ImageSource, PathPromptOptions,
    RenderImage, SharedString, Styled, div, img, prelude::*, px,
};

use super::icons::{check_icon, close_x_icon, gamepad_icon, plus_icon, trash_icon};
use super::spectrum::motion::enter_slide;
use super::spectrum::{
    MotionPrefs, SpActionButton, SpButton, SpDivider, SpListRow, SpSection, SpStatusLight,
    SpSwitch, StatusTone,
};
use super::theme::{Theme, color};
use super::widgets::text_tooltip;
use super::{DsMasterView, NOTICE_ERROR_TTL, NOTICE_TTL};
use crate::emu::EmulationMode;
use crate::engine::profiles_store::NamedProfile;
use crate::engine::{RunningApp, exe_icon, known_exe_path, remember_exe_path, running_apps};
use crate::i18n::{t, t_args, t_args_str, t_str};
use crate::protocol::Transport;

const LIST_W: f32 = 248.0;
const PICKER_MAX_H: f32 = 300.0;
const ICON: f32 = 20.0;

/// Fades an element in while it slides `dy` px into place; replays whenever `id` is new
/// (e.g. per profile, so switching profiles animates). Short-circuits when Reduce motion is on.
fn enter<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<SharedString>,
    ms: u64,
    dy: f32,
    reduced: bool,
) -> AnyElement {
    enter_slide(el, gpui::ElementId::Name(id.into()), ms, dy, reduced)
}

/// An app's icon, or a letter tile when it is unknown.
fn icon_tile(icon: Option<Arc<RenderImage>>, exe: &str, theme: &Theme) -> gpui::AnyElement {
    match icon {
        Some(icon) => img(ImageSource::Render(icon))
            .size(px(ICON))
            .flex_shrink_0()
            .into_any_element(),
        None => div()
            .size(px(ICON))
            .flex_shrink_0()
            .rounded(px(5.0))
            .bg(color(theme.bg_control))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(11.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(color(theme.text_secondary))
            .child(
                exe.chars()
                    .next()
                    .map(|c| c.to_ascii_uppercase().to_string())
                    .unwrap_or_default(),
            )
            .into_any_element(),
    }
}

/// The game picker while it is open: apps with a window when it opened.
pub struct GamePicker {
    running: Vec<RunningApp>,
}

impl DsMasterView {
    /// The icon of an executable DSMaster has seen this session (cached; `None` until then).
    fn app_icon(&self, exe: &str) -> Option<Arc<RenderImage>> {
        if let Some(hit) = self.app_icons.borrow().get(exe) {
            return hit.clone();
        }
        let path = known_exe_path(exe)?;
        let icon = exe_icon(&path).and_then(|(w, h, bgra)| {
            let frame = image::Frame::new(image::RgbaImage::from_raw(w, h, bgra)?);
            Some(Arc::new(RenderImage::new(vec![frame])))
        });
        self.app_icons
            .borrow_mut()
            .insert(exe.to_owned(), icon.clone());
        icon
    }

    /// The profile shown on the right: the picked one, else the active one.
    fn viewed_profile(&self) -> Option<&NamedProfile> {
        let name = self
            .profile_view
            .as_deref()
            .unwrap_or(&self.config.active_profile);
        self.config
            .profiles
            .iter()
            .find(|p| p.name == name)
            .or_else(|| self.config.profiles.first())
    }

    /// Links `exe` to `profile`; an app switches to one profile only, so it leaves any other.
    fn add_game(&mut self, profile: &str, exe: String, cx: &mut Context<Self>) {
        let exe = exe.to_ascii_lowercase();
        let mut moved_from = None;
        for p in &mut self.config.profiles {
            if p.name == profile {
                if !p.has_game(&exe) {
                    p.games.push(exe.clone());
                }
            } else if p.has_game(&exe) {
                p.games.retain(|g| !g.eq_ignore_ascii_case(&exe));
                moved_from = Some(p.name.clone());
            }
        }
        if let Some(from) = moved_from {
            self.set_status_notice(
                t_args_str(
                    "profiles-moved-game",
                    &[("exe", exe.as_str().into()), ("from", from.as_str().into())],
                ),
                Some(NOTICE_TTL),
            );
        }
        self.game_picker = None;
        self.commit_config(cx);
    }

    fn remove_game(&mut self, profile: &str, exe: &str, cx: &mut Context<Self>) {
        if let Some(p) = self.config.profiles.iter_mut().find(|p| p.name == profile) {
            p.games.retain(|g| !g.eq_ignore_ascii_case(exe));
        }
        self.commit_config(cx);
    }

    /// Opens the system file dialog and links the chosen executable.
    fn browse_for_game(&mut self, profile: String, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t("profiles-link-game-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(exe) = paths.first().and_then(|p| remember_exe_path(p)) else {
                return;
            };
            let _ = this.update(cx, |view, cx| view.add_game(&profile, exe, cx));
        })
        .detach();
    }

    fn import_profile_from_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(raw) = cx.read_from_clipboard().and_then(|i| i.text()) else {
            self.set_status_notice(t("profiles-clipboard-empty"), Some(NOTICE_TTL));
            cx.notify();
            return;
        };
        let imported = toml::from_str::<NamedProfile>(&raw).ok().or_else(|| {
            toml::from_str::<crate::engine::ControllerProfile>(&raw)
                .ok()
                .map(|settings| NamedProfile {
                    name: t_str("profiles-imported-default-name"),
                    games: Vec::new(),
                    settings,
                })
        });
        let Some(mut prof) = imported else {
            self.set_status_notice(t("profiles-clipboard-invalid"), Some(NOTICE_ERROR_TTL));
            cx.notify();
            return;
        };
        let base_name = if prof.name.trim().is_empty() {
            t_str("profiles-imported-default-name")
        } else {
            prof.name.trim().to_owned()
        };
        let name = self.unique_profile_name(&base_name);
        prof.name = name.clone();
        // Imported games would silently steal apps from existing profiles.
        prof.games.clear();
        self.config.profiles.push(prof);
        self.set_controller_profile(self.edit_mac(), Some(name.clone()));
        self.profile_view = None;
        self.commit_config(cx);
        self.set_status_notice(
            t_args_str("profiles-imported-notice", &[("name", name.as_str().into())]),
            Some(NOTICE_TTL),
        );
        cx.notify();
    }

    pub(super) fn import_profiles_from_dsx(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = crate::engine::dsx_import::find_savefile() else {
            self.set_status_notice(t("profiles-dsx-not-installed"), Some(NOTICE_ERROR_TTL));
            cx.notify();
            return;
        };
        let imported = crate::engine::dsx_import::import_profiles(&dir);
        if imported.is_empty() {
            self.set_status_notice(t("profiles-dsx-none-found"), Some(NOTICE_ERROR_TTL));
            cx.notify();
            return;
        }
        let count = imported.len();
        // A fresh install only has the untouched starter profile: replace it and pick up
        // where DSX left off.
        let fresh = self.config.profiles == crate::engine::profiles_store::AppConfig::default().profiles;
        if fresh {
            self.config.profiles.clear();
            self.config.active_profile = crate::engine::dsx_import::last_used_profile(&dir)
                .filter(|n| imported.iter().any(|p| &p.name == n))
                .unwrap_or_else(|| imported[0].name.clone());
        }
        for mut prof in imported {
            prof.name = self.unique_profile_name(prof.name.trim());
            // Keep only games no existing profile already claims.
            prof.games
                .retain(|g| !self.config.profiles.iter().any(|p| p.has_game(g)));
            self.config.profiles.push(prof);
        }
        self.profile_view = None;
        self.commit_config(cx);
        self.set_status_notice(
            t_args_str("profiles-dsx-imported", &[("count", count.into())]),
            Some(NOTICE_TTL),
        );
        cx.notify();
    }

    fn unique_profile_name(&self, base: &str) -> String {
        let mut name = base.to_owned();
        let mut n = 2usize;
        while self.config.profiles.iter().any(|p| p.name == name) {
            name = format!("{base} ({n})");
            n += 1;
        }
        name
    }

    fn duplicate_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(src) = self
            .config
            .profiles
            .iter()
            .find(|p| p.name == name)
            .cloned()
        else {
            return;
        };
        let copy = self.unique_profile_name(&src.name);
        self.config.profiles.push(NamedProfile {
            name: copy.clone(),
            games: Vec::new(),
            settings: src.settings,
        });
        self.profile_view = Some(copy);
        self.commit_config(cx);
    }

    fn copy_profile_toml(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(p) = self.config.profiles.iter().find(|p| p.name == name) else {
            return;
        };
        match toml::to_string_pretty(p) {
            Ok(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.set_status_notice(
                    t_args_str("profiles-copied-toml", &[("name", name.into())]),
                    Some(NOTICE_TTL),
                );
            }
            Err(e) => self.set_status_notice(
                t_args_str("profiles-export-failed", &[("err", e.to_string().into())]),
                Some(NOTICE_ERROR_TTL),
            ),
        }
        cx.notify();
    }

    fn reset_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(p) = self.config.profiles.iter_mut().find(|p| p.name == name) {
            p.settings = crate::engine::ControllerProfile::default();
        }
        self.sync_picker_hsv();
        self.commit_config(cx);
    }

    pub(super) fn render_profiles_page(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.render_profiles_header(cx))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_4()
                    .child(self.render_profile_list(cx))
                    .child(self.render_profile_detail(cx)),
            )
    }

    fn render_profiles_header(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(22.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(theme.gray_900))
                            .child(t("profiles-title")),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(color(theme.text_muted))
                            .child(t("profiles-subtitle")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .h(px(32.0))
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .px_3()
                            .rounded(px(8.0))
                            .bg(color(theme.bg_panel))
                            .border_1()
                            .border_color(color(theme.border_divider))
                            .child(
                                SpSwitch::new("prof-auto-sw", self.config.auto_switch_profiles)
                                    .emphasized(true)
                                    .label(t("profiles-auto-switch"))
                                    .on_change({
                                        let view = view_weak.clone();
                                        move |checked, _, cx| {
                                            let _ = view.update(cx, |this, cx| {
                                                this.config.auto_switch_profiles = checked;
                                                this.commit_config(cx);
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        SpButton::new("prof-import-btn", t("action-import"))
                            .secondary()
                            .small()
                            .on_click({
                                let view = view_weak.clone();
                                move |_, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.import_profile_from_clipboard(cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        SpButton::new("prof-import-dsx-btn", t("profiles-import-dsx"))
                            .secondary()
                            .small()
                            .on_click({
                                let view = view_weak.clone();
                                move |_, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.import_profiles_from_dsx(cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        SpButton::new("prof-create-btn", t("profiles-new"))
                            .accent()
                            .small()
                            .icon(plus_icon(12.0, theme.accent_fg))
                            .on_click({
                                let view = view_weak.clone();
                                move |_, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.create_profile(cx);
                                        this.profile_view = None;
                                    });
                                }
                            }),
                    ),
            )
    }

    fn render_profile_list(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let viewed = self.viewed_profile().map(|p| p.name.clone());
        let mut list = div()
            .w(px(LIST_W))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .p(px(8.0))
            .rounded(px(8.0))
            .bg(color(theme.bg_panel))
            .border_1()
            .border_color(color(theme.border_divider));
        for (idx, p) in self.config.profiles.iter().enumerate() {
            let selected = viewed.as_deref() == Some(p.name.as_str());
            let active = p.name == self.config.active_profile;
            let games = match p.games.len() {
                0 => t_str("profiles-no-games"),
                1 => p.games[0].clone(),
                n => t_args_str("profiles-games-count", &[("count", n.into())]),
            };
            let pick = p.name.clone();
            let row_key = format!("prof-row-in-{}", p.name);
            let mut row = SpListRow::new(
                SharedString::from(format!("prof-row-{idx}")),
                p.name.clone(),
            )
            .selected(selected)
            .on_click({
                let view = view_weak.clone();
                move |_, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.profile_view = Some(pick.clone());
                        this.confirm_delete = None;
                        this.game_picker = None;
                        cx.notify();
                    });
                }
            });
            if active {
                row = row.trailing(SpStatusLight::new(t("state-active"), StatusTone::Positive));
            } else {
                row = row.trailing(
                    div()
                        .text_size(px(11.5))
                        .text_color(color(theme.text_muted))
                        .child(games),
                );
            }
            list = list.child(enter(
                div().child(row),
                row_key,
                160,
                0.0,
                MotionPrefs::reduced(cx),
            ));
        }
        list
    }

    fn render_profile_detail(&self, cx: &mut Context<Self>) -> Div {
        let view_weak = cx.entity().downgrade();
        let Some(p) = self.viewed_profile() else {
            return div()
                .flex_1()
                .min_w(px(0.0))
                .child(SpSection::untitled());
        };
        let name = p.name.clone();
        let active = name == self.config.active_profile;

        let emu = match p.settings.emulation {
            EmulationMode::Xbox360 => t_str("emu-xbox360"),
            EmulationMode::DualShock4 => t_str("emu-ds4"),
            EmulationMode::DualSense => t_str("emu-dualsense"),
            EmulationMode::None => t_str("emu-passthrough"),
        };
        let remapped = match p.settings.button_map.custom_count() {
            0 => t_str("profiles-default-buttons"),
            n => t_args_str("profiles-remapped-buttons", &[("count", n.into())]),
        };
        let curve = p.settings.left_stick.curve.label();
        let summary = t_args_str(
            "profiles-summary",
            &[
                ("emu", emu.as_str().into()),
                ("curve", curve.as_ref().into()),
                ("remapped", remapped.as_str().into()),
            ],
        );

        let activate = name.clone();
        let header_action = if active {
            SpStatusLight::new(t("profiles-active-badge"), StatusTone::Positive).into_any_element()
        } else {
            SpButton::new("prof-activate", t("profiles-activate"))
                .accent()
                .small()
                .on_click({
                    let view = view_weak.clone();
                    move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.config.active_profile = activate.clone();
                            this.sync_picker_hsv();
                            this.commit_config(cx);
                        });
                    }
                })
                .into_any_element()
        };

        let card = SpSection::new(name.clone())
            .subtitle(summary)
            .action(header_action)
            .when_some(self.render_controllers(&name, cx), |sec, ctl| {
                sec.child(ctl)
            })
            .child(self.render_games(p, cx))
            .child(self.render_profile_actions(&name, cx));

        div().flex_1().min_w(px(0.0)).child(enter(
            div().w_full().flex_shrink_0().child(card),
            format!("prof-detail-{name}"),
            220,
            8.0,
            MotionPrefs::reduced(cx),
        ))
    }

    /// Which connected controllers use this profile. Shown once there is a choice to make:
    /// two or more controllers, or one that is pinned.
    fn render_controllers(&self, profile: &str, cx: &mut Context<Self>) -> Option<Div> {
        let theme = Theme::of(cx);
        let pads: Vec<(usize, [u8; 6], Transport)> = self
            .snapshots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.active)
            .map(|(i, s)| (i, s.mac_address, s.transport))
            .collect();
        let any_pinned = pads
            .iter()
            .any(|(_, mac, _)| self.config.pinned_profile(*mac).is_some());
        if pads.len() < 2 && !any_pinned {
            return None;
        }
        let mut list = div().flex().flex_col().gap_1p5();
        for (i, mac, transport) in pads {
            let pinned = self.config.pinned_profile(mac) == Some(profile);
            let uses = self.config.profile_name_for(mac) == profile;
            let pick = profile.to_owned();
            let state = if pinned {
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .pr_1()
                            .text_size(px(13.0))
                            .text_color(color(theme.text_primary))
                            .child(t("toolbar-pinned")),
                    )
                    .child(
                        div()
                            .id(("prof-pad-unpin", i))
                            .size(px(30.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(color(theme.bg_control_hover)))
                            .tooltip(text_tooltip(t("profiles-unpin-tip")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_controller_profile(mac, None);
                                this.commit_config(cx);
                            }))
                            .child(close_x_icon(12.0, theme.text_secondary)),
                    )
            } else if uses {
                div()
                    .pr_2()
                    .text_size(px(13.0))
                    .text_color(color(theme.text_muted))
                    .child(t("profiles-following-active"))
            } else {
                div().child(
                    div()
                        .id(("prof-pad-use", i))
                        .h(px(28.0))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(6.0))
                        .text_size(px(13.0))
                        .text_color(color(theme.text_primary))
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(color(theme.bg_control_hover))
                                .text_color(color(theme.text_heading))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_controller_profile(mac, Some(pick.clone()));
                            this.commit_config(cx);
                        }))
                        .child(t("profiles-use-here")),
                )
            };
            list = list.child(
                div()
                    .h(px(40.0))
                    .pl_3()
                    .pr_1()
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded(px(8.0))
                    .bg(color(theme.gray_100))
                    .border_1()
                    .border_color(color(theme.border_divider))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(gamepad_icon(15.0, theme.text_secondary))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .child(t_args("sidebar-pad", &[("index", (i + 1).into())])),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(color(theme.text_muted))
                                    .child(match transport {
                                        Transport::Usb => "USB",
                                        Transport::Bluetooth => "Bluetooth",
                                    }),
                            ),
                    )
                    .child(state),
            );
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(t("profiles-controllers-title")),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(color(theme.text_muted))
                                .child(t("profiles-controllers-desc")),
                        ),
                )
                .child(list),
        )
    }

    fn render_games(&self, p: &NamedProfile, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let open = self.game_picker.is_some();
        let mut toggle_picker = SpActionButton::new("prof-add-game")
            .label(if open {
                t("action-done")
            } else {
                t("profiles-add-game")
            })
            .small()
            .selected(open)
            .on_click({
                let view = view_weak.clone();
                move |_, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.game_picker = match this.game_picker {
                            Some(_) => None,
                            None => Some(GamePicker {
                                running: running_apps(),
                            }),
                        };
                        cx.notify();
                    });
                }
            });
        if !open {
            toggle_picker = toggle_picker.icon(plus_icon(11.0, theme.text_secondary));
        }
        let mut section = div().flex().flex_col().gap_3().child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(t("profiles-games-title")),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(color(if self.config.auto_switch_profiles {
                                    theme.text_muted
                                } else {
                                    theme.notice
                                }))
                                .child(if self.config.auto_switch_profiles {
                                    t("profiles-games-desc-on")
                                } else {
                                    t("profiles-games-desc-off")
                                }),
                        ),
                )
                .child(toggle_picker),
        );

        let mut list = div().flex().flex_col().gap_1p5();
        if p.games.is_empty() {
            list = list.child(
                div()
                    .text_size(px(13.0))
                    .text_color(color(theme.text_muted))
                    .child(t("profiles-games-empty")),
            );
        }
        for (i, exe) in p.games.iter().enumerate() {
            let (profile, game) = (p.name.clone(), exe.clone());
            list = list.child(enter(
                div()
                    .h(px(40.0))
                    .pl_3()
                    .pr_1()
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded(px(8.0))
                    .bg(color(theme.gray_100))
                    .border_1()
                    .border_color(color(theme.border_divider))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(icon_tile(self.app_icon(exe), exe, &theme))
                            .child(div().text_size(px(13.0)).child(exe.clone())),
                    )
                    .child(
                        div()
                            .id(("prof-game-rm", i))
                            .size(px(30.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(color(theme.bg_control_hover)))
                            .tooltip(text_tooltip(t("action-remove")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_game(&profile, &game, cx);
                            }))
                            .child(close_x_icon(12.0, theme.text_secondary)),
                    ),
                format!("prof-game-in-{}-{exe}", p.name),
                180,
                4.0,
                MotionPrefs::reduced(cx),
            ));
        }
        section = section.child(list);

        if let Some(picker) = &self.game_picker {
            section = section.child(self.render_game_picker(p, picker, cx));
        }
        section
    }

    fn render_game_picker(
        &self,
        p: &NamedProfile,
        picker: &GamePicker,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = Theme::of(cx);
        let recent: Vec<String> = self
            .engine
            .as_ref()
            .map(|e| e.recent_foreground_exes())
            .unwrap_or_default()
            .into_iter()
            .filter(|exe| !picker.running.iter().any(|a| &a.exe == exe))
            .collect();
        let nothing_to_offer = picker.running.is_empty() && recent.is_empty();

        let heading = |text: SharedString| {
            div()
                .px_2()
                .pt_2()
                .pb_1()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.text_muted))
                .child(text)
        };
        let mut list = div()
            .id("prof-picker")
            .max_h(px(PICKER_MAX_H))
            .overflow_y_scroll()
            .flex()
            .flex_col();
        let item = |key: String, title: String, exe: Option<String>| {
            let linked = p.has_game(exe.as_deref().unwrap_or(&title));
            let pick = exe.clone().unwrap_or_else(|| title.clone());
            let icon = icon_tile(self.app_icon(&pick), &pick, &theme);
            let profile = p.name.clone();
            div()
                .id(SharedString::from(key))
                .flex_shrink_0()
                .h(px(38.0))
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded(px(6.0))
                .when(!linked, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(color(theme.bg_control_hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.add_game(&profile, pick.clone(), cx);
                        }))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .child(icon)
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(color(if linked {
                                    theme.text_muted
                                } else {
                                    theme.text_primary
                                }))
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(title),
                        )
                        .children(exe.map(|e| {
                            div()
                                .flex_shrink_0()
                                .text_size(px(12.0))
                                .text_color(color(theme.text_muted))
                                .child(e)
                        })),
                )
                .when(linked, |d| d.child(check_icon(14.0, theme.accent_default)))
        };
        if !picker.running.is_empty() {
            list = list.child(heading(t("profiles-picker-running")));
            for (i, app) in picker.running.iter().enumerate() {
                list = list.child(item(
                    format!("prof-run-{i}"),
                    app.title.clone(),
                    Some(app.exe.clone()),
                ));
            }
        }
        if !recent.is_empty() {
            list = list.child(heading(t("profiles-picker-recent")));
            for (i, exe) in recent.into_iter().enumerate() {
                list = list.child(item(format!("prof-recent-{i}"), exe, None));
            }
        }
        if nothing_to_offer {
            list = list.child(
                div()
                    .px_2()
                    .py_2()
                    .text_size(px(13.0))
                    .text_color(color(theme.text_muted))
                    .child(t("profiles-picker-empty")),
            );
        }

        let profile = p.name.clone();
        let panel = div()
            .p_1()
            .rounded(px(10.0))
            .bg(color(theme.bg_popover))
            .border_1()
            .border_color(color(theme.border_field))
            .flex()
            .flex_col()
            .child(list)
            .child(div().h(px(1.0)).my_1().bg(color(theme.border_divider)))
            .child(
                div()
                    .id("prof-browse")
                    .h(px(38.0))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(6.0))
                    .text_size(px(13.0))
                    .text_color(color(theme.text_secondary))
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(color(theme.bg_control_hover))
                            .text_color(color(theme.text_heading))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.browse_for_game(profile.clone(), cx);
                    }))
                    .child(plus_icon(12.0, theme.text_secondary))
                    .child(t("profiles-browse-exe")),
            );
        enter(panel, "prof-picker-in", 200, -6.0, MotionPrefs::reduced(cx))
    }

    fn render_profile_actions(&self, name: &str, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let ask = name.to_owned();
        let (dup, copy, reset, del) = (
            name.to_owned(),
            name.to_owned(),
            name.to_owned(),
            name.to_owned(),
        );
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                SpButton::new("prof-dup", t("profiles-duplicate"))
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.duplicate_profile(&dup, cx);
                            });
                        }
                    }),
            )
            .child(
                SpButton::new("prof-copy", t("profiles-copy-toml"))
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.copy_profile_toml(&copy, cx);
                            });
                        }
                    }),
            )
            .child(
                SpButton::new("prof-reset", t("profiles-reset-settings"))
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.reset_profile(&reset, cx);
                            });
                        }
                    }),
            );
        if self.config.profiles.len() > 1 {
            row = row.child(div().flex_1());
            if self.confirm_delete.as_deref() == Some(name) {
                row = row.child(enter(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .pr_1()
                                .text_size(px(13.0))
                                .text_color(color(theme.text_secondary))
                                .child(t_args(
                                    "profiles-delete-confirm-msg",
                                    &[("name", name.into())],
                                )),
                        )
                        .child(
                            SpButton::new("prof-del-cancel", t("action-cancel"))
                                .quiet()
                                .small()
                                .on_click({
                                    let view = view_weak.clone();
                                    move |_, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.confirm_delete = None;
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(
                            SpButton::new("prof-del-confirm", t("profiles-delete-confirm-btn"))
                                .negative()
                                .small()
                                .icon(trash_icon(13.0, theme.negative))
                                .on_click({
                                    let view = view_weak.clone();
                                    move |_, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.confirm_delete = None;
                                            this.delete_profile(&del, cx);
                                            this.profile_view = None;
                                            this.game_picker = None;
                                        });
                                    }
                                }),
                        ),
                    format!("prof-del-ask-{name}"),
                    160,
                    0.0,
                    MotionPrefs::reduced(cx),
                ));
            } else {
                row = row.child(
                    SpButton::new("prof-del", t("action-delete"))
                        .negative()
                        .small()
                        .icon(trash_icon(13.0, theme.negative))
                        .on_click({
                            let view = view_weak;
                            move |_, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.confirm_delete = Some(ask.clone());
                                    cx.notify();
                                });
                            }
                        }),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(SpDivider::horizontal())
            .child(row)
    }
}
