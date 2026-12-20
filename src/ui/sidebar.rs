use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, FontWeight, SharedString, Window, div, ease_out_quint,
    prelude::*, px,
};

use super::icons::{
    gamepad_icon, gyro_icon, info_icon, layers_icon, settings_icon, speaker_icon, stick_icon,
    sun_icon, trigger_icon,
};
use super::spectrum::motion::{BASE_MS, FAST_MS, lerp};
use super::spectrum::{MotionPrefs, SpActionButton, SpActionGroup, SpDivider, SpNavItem};
use super::theme::{FONT_MONO, Theme, color};
use super::{ActivePage, DsMasterView};
use crate::i18n::{t, t_args};

struct SidebarRailState {
    last_idx: Option<usize>,
    from_idx: Option<usize>,
    anim_gen: u64,
}

impl DsMasterView {
    /// Unified 224px flat Spectrum left navigation pane (zero floating cards).
    pub(super) fn render_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let on_ctrl = self.page.is_controller_section();
        let on_prof = self.page == ActivePage::Profiles;
        let on_set = self.page == ActivePage::Settings;
        let profile_count = self.config.profiles.len();
        let count = self.handles.len();

        let settings_trailing = self.available_update.as_ref().map(|rel| {
            div()
                .px(px(6.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(theme.accent_subtle)
                .border_1()
                .border_color(color(theme.accent_default))
                .text_size(px(11.0))
                .font_family(FONT_MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.accent_default))
                .whitespace_nowrap()
                .child(format!("v{}", rel.version))
        });

        let primary_nav = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                SpNavItem::new("sidebar-nav-controller", t("nav-controller"))
                    .icon(gamepad_icon(
                        16.0,
                        if on_ctrl {
                            theme.gray_900
                        } else {
                            theme.gray_700
                        },
                    ))
                    .soft_current(on_ctrl)
                    .show_indicator(false)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                if !this.page.is_controller_section() {
                                    this.page = ActivePage::QuickSettings;
                                    cx.notify();
                                }
                            });
                        }
                    }),
            )
            .child(
                SpNavItem::new("sidebar-nav-profiles", t("nav-profiles"))
                    .icon(layers_icon(
                        16.0,
                        if on_prof {
                            theme.gray_900
                        } else {
                            theme.gray_700
                        },
                    ))
                    .trailing(
                        div()
                            .text_size(px(12.0))
                            .font_family(FONT_MONO)
                            .text_color(color(theme.gray_700))
                            .child(format!("{profile_count}")),
                    )
                    .current(on_prof)
                    .show_indicator(on_prof)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.page = ActivePage::Profiles;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child({
                let mut item = SpNavItem::new("sidebar-nav-settings", t("nav-settings"))
                    .icon(settings_icon(
                        16.0,
                        if on_set {
                            theme.gray_900
                        } else {
                            theme.gray_700
                        },
                    ))
                    .current(on_set)
                    .show_indicator(on_set)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.page = ActivePage::Settings;
                                cx.notify();
                            });
                        }
                    });
                if let Some(badge) = settings_trailing {
                    item = item.trailing(badge);
                }
                item
            });

        // Multi-controller selector shown right above the Controller sub-navigation when 2+ pads exist.
        let pad_switcher = (count > 1).then(|| {
            let mut group = SpActionGroup::new();
            for idx in 0..count {
                let active = idx == self.selected_idx;
                group = group.child(
                    SpActionButton::new(SharedString::from(format!("sidebar-dev-slot-{idx}")))
                        .label(t_args("sidebar-pad", &[("index", (idx + 1).into())]))
                        .small()
                        .selected(active)
                        .on_click({
                            let view = view_weak.clone();
                            move |window, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.selected_idx = idx;
                                    this.sync_picker_hsv();
                                    this.sync_theme(window.appearance(), cx);
                                    cx.notify();
                                });
                            }
                        }),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .px(px(4.0))
                .child(
                    div()
                        .px(px(8.0))
                        .text_size(px(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(theme.gray_700))
                        .child(t_args("sidebar-active-controller", &[("count", count.into())])),
                )
                .child(div().flex().flex_wrap().child(group))
        });

        let sub_icon_col = |p: ActivePage| {
            if self.page == p {
                theme.gray_900
            } else {
                theme.gray_700
            }
        };

        let make_sub = |id: &'static str, label: SharedString, icon: Div, target: ActivePage| {
            let active = self.page == target;
            SpNavItem::new(id, label)
                .icon(icon)
                .current(active)
                .show_indicator(false)
                .on_click({
                    let view = view_weak.clone();
                    move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.page = target;
                            cx.notify();
                        });
                    }
                })
        };

        let active_sub_idx = match self.page {
            ActivePage::QuickSettings => Some(0),
            ActivePage::Sticks => Some(1),
            ActivePage::Triggers => Some(2),
            ActivePage::Audio => Some(3),
            ActivePage::Lighting => Some(4),
            ActivePage::MotionRemap => Some(5),
            ActivePage::DeviceInfo => Some(6),
            ActivePage::Profiles | ActivePage::Settings => None,
        };
        let reduced = MotionPrefs::reduced(cx);
        let rail_state = window.use_keyed_state("sidebar-sub-rail", cx, |_, _| SidebarRailState {
            last_idx: active_sub_idx,
            from_idx: active_sub_idx,
            anim_gen: 0,
        });
        let (from_idx, rail_gen) = rail_state.update(cx, |s, _| {
            if s.last_idx != active_sub_idx {
                s.from_idx = s.last_idx;
                s.last_idx = active_sub_idx;
                s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
            }
            (s.from_idx, s.anim_gen)
        });

        // Each sub-nav SpNavItem is 32px tall with 2px vertical gap (34px pitch);
        // the 16px rail centers at y = idx * 34 + 8.
        let mut sub_items = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(make_sub(
                "sidebar-sub-overview",
                t("nav-overview"),
                layers_icon(15.0, sub_icon_col(ActivePage::QuickSettings)),
                ActivePage::QuickSettings,
            ))
            .child(make_sub(
                "sidebar-sub-sticks",
                t("nav-sticks"),
                stick_icon(15.0, sub_icon_col(ActivePage::Sticks)),
                ActivePage::Sticks,
            ))
            .child(make_sub(
                "sidebar-sub-triggers",
                t("nav-triggers"),
                trigger_icon(15.0, sub_icon_col(ActivePage::Triggers)),
                ActivePage::Triggers,
            ))
            .child(make_sub(
                "sidebar-sub-audio",
                t("nav-audio"),
                speaker_icon(15.0, sub_icon_col(ActivePage::Audio)),
                ActivePage::Audio,
            ))
            .child(make_sub(
                "sidebar-sub-lighting",
                t("nav-lighting"),
                sun_icon(15.0, sub_icon_col(ActivePage::Lighting)),
                ActivePage::Lighting,
            ))
            .child(make_sub(
                "sidebar-sub-motion",
                t("nav-motion"),
                gyro_icon(15.0, sub_icon_col(ActivePage::MotionRemap)),
                ActivePage::MotionRemap,
            ))
            .child(make_sub(
                "sidebar-sub-devinfo",
                t("nav-device-info"),
                info_icon(15.0, sub_icon_col(ActivePage::DeviceInfo)),
                ActivePage::DeviceInfo,
            ));

        if let Some(to_idx) = active_sub_idx {
            let to_y = (to_idx as f32) * 34.0 + 8.0;
            let rail = div()
                .absolute()
                .left(px(0.0))
                .w(px(3.0))
                .rounded_full()
                .bg(color(theme.accent_default));
            if reduced || rail_gen == 0 {
                sub_items = sub_items.child(rail.top(px(to_y)).h(px(16.0)));
            } else if let Some(prev_idx) = from_idx {
                let from_y = (prev_idx as f32) * 34.0 + 8.0;
                sub_items = sub_items.child(rail.h(px(16.0)).with_animation(
                    ("sidebar-rail-glide", rail_gen),
                    Animation::new(Duration::from_millis(BASE_MS - 15))
                        .with_easing(ease_out_quint()),
                    move |el, t| el.top(px(lerp(from_y, to_y, t))),
                ));
            } else {
                sub_items = sub_items.child(rail.with_animation(
                    ("sidebar-rail-enter", rail_gen),
                    Animation::new(Duration::from_millis(FAST_MS)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let h = lerp(6.0, 16.0, t);
                        el.top(px(to_y + (16.0 - h) * 0.5)).h(px(h)).opacity(t)
                    },
                ));
            }
        }

        let sub_nav = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(12.0))
                    .pb(px(6.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(theme.gray_700))
                    .child(t("nav-controller")),
            )
            .child(sub_items);

        let footer = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(SpDivider::horizontal())
            .child(
                div()
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.0))
                    .text_color(color(theme.gray_600))
                    .child("DSMaster")
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                    ),
            );

        div()
            .w(px(224.0))
            .flex_shrink_0()
            .h_full()
            .bg(color(theme.bg_panel))
            .border_r_1()
            .border_color(color(theme.border_divider))
            .p_3()
            .flex()
            .flex_col()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(primary_nav)
                    .child(SpDivider::horizontal())
                    .children(pad_switcher)
                    .child(sub_nav),
            )
            .child(footer)
    }
}
