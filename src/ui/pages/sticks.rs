use gpui::{Context, Div, FontWeight, SharedString, div, prelude::*, px};

use crate::engine::profile::{DeadzoneShape, ResponseCurve, StickTuning};
use crate::i18n::t;
use crate::ui::spectrum::{
    SpActionButton, SpActionGroup, SpDivider, SpPicker, SpSection, SpSegmentedControl,
    SpSettingRow,
};
use crate::ui::theme::{Theme, color};
use crate::ui::widgets::{deadzone_showcase, response_curve_chart};
use crate::ui::{ActiveSlider, DsMasterView, MAX_OUTER_DZ, MAX_STICK_DZ};

impl DsMasterView {
    #[allow(clippy::too_many_arguments)]
    fn render_stick_card(
        &self,
        title: SharedString,
        prefix: &'static str,
        tuning: StickTuning,
        raw: [u8; 2],
        out: [u8; 2],
        connected: bool,
        is_left: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();

        let (dz_slider, outer_slider, adz_slider) = if is_left {
            (
                ActiveSlider::LeftInner,
                ActiveSlider::LeftOuter,
                ActiveSlider::LeftAnti,
            )
        } else {
            (
                ActiveSlider::RightInner,
                ActiveSlider::RightOuter,
                ActiveSlider::RightAnti,
            )
        };

        let dz_row = self.render_sp_slider(
            format!("{prefix}-dz-slider"),
            t("sticks-inner-dz"),
            format!("{}%", (tuning.deadzone * 100.0).round() as u32),
            tuning.deadzone / MAX_STICK_DZ,
            0.01 / MAX_STICK_DZ,
            true,
            false,
            dz_slider,
            cx,
        );

        let mut outer_row = self.render_sp_slider(
            format!("{prefix}-outer-slider"),
            t("sticks-outer-dz"),
            format!("{}%", (tuning.outer_deadzone * 100.0).round() as u32),
            tuning.outer_deadzone / MAX_OUTER_DZ,
            0.01 / MAX_OUTER_DZ,
            false,
            false,
            outer_slider,
            cx,
        );
        if tuning.outer_deadzone > 0.001 {
            outer_row = outer_row.positive();
        }

        let adz_row = self.render_sp_slider(
            format!("{prefix}-adz-slider"),
            t("sticks-anti-dz"),
            format!("{}%", (tuning.anti_deadzone * 100.0).round() as u32),
            tuning.anti_deadzone / MAX_STICK_DZ,
            0.01 / MAX_STICK_DZ,
            false,
            false,
            adz_slider,
            cx,
        );

        let shape_idx = DeadzoneShape::ALL
            .iter()
            .position(|&s| s == tuning.shape)
            .unwrap_or(0);
        let shape_seg = SpSegmentedControl::new(
            SharedString::from(format!("{prefix}-shape-seg")),
            DeadzoneShape::ALL.iter().map(|s| s.label()).collect(),
        )
        .selected(shape_idx)
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&shape) = DeadzoneShape::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        if is_left {
                            s.left_stick.shape = shape;
                        } else {
                            s.right_stick.shape = shape;
                        }
                        this.commit_config(cx);
                    });
                }
            }
        });

        let curve_idx = ResponseCurve::ALL
            .iter()
            .position(|&c| c == tuning.curve)
            .unwrap_or(0);
        let curve_picker = SpPicker::new(
            SharedString::from(format!("{prefix}-curve-picker")),
            ResponseCurve::ALL.iter().map(|c| c.label()).collect(),
        )
        .selected(curve_idx)
        .min_w(px(156.0))
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&curve) = ResponseCurve::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        if is_left {
                            s.left_stick.curve = curve;
                        } else {
                            s.right_stick.curve = curve;
                        }
                        this.commit_config(cx);
                    });
                }
            }
        });

        let invert_group = SpActionGroup::new()
            .child(
                SpActionButton::new(SharedString::from(format!("{prefix}-invx")))
                    .label(t("sticks-invert-x"))
                    .small()
                    .selected(tuning.invert_x)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                if is_left {
                                    s.left_stick.invert_x = !s.left_stick.invert_x;
                                } else {
                                    s.right_stick.invert_x = !s.right_stick.invert_x;
                                }
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new(SharedString::from(format!("{prefix}-invy")))
                    .label(t("sticks-invert-y"))
                    .small()
                    .selected(tuning.invert_y)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                if is_left {
                                    s.left_stick.invert_y = !s.left_stick.invert_y;
                                } else {
                                    s.right_stick.invert_y = !s.right_stick.invert_y;
                                }
                                this.commit_config(cx);
                            });
                        }
                    }),
            );

        let mut header_actions = div().flex().items_center().gap_2();
        if is_left {
            header_actions = header_actions.child(
                SpActionButton::new("ls-copy-to-right")
                    .label(t("sticks-copy-l-to-r"))
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.right_stick = s.left_stick;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }
        header_actions = header_actions.child(
            SpActionButton::new(SharedString::from(format!("{prefix}-reset")))
                .label(t("action-reset"))
                .small()
                .on_click({
                    let view = view_weak;
                    move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            let s = this.config.settings_mut_for(this.edit_mac());
                            if is_left {
                                s.left_stick = StickTuning::default();
                            } else {
                                s.right_stick = StickTuning::default();
                            }
                            this.commit_config(cx);
                        });
                    }
                }),
        );

        let section = SpSection::new(title)
            .action(header_actions)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_around()
                    .gap_4()
                    .py_1()
                    .child(deadzone_showcase(raw, out, tuning, connected, &theme))
                    .child(response_curve_chart(raw, tuning, &theme)),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(dz_row)
                    .child(outer_row)
                    .child(adz_row)
                    .child(SpDivider::horizontal())
                    .child(SpSettingRow::new(t("sticks-dz-shape"), shape_seg))
                    .child(SpSettingRow::new(t("sticks-response-curve"), curve_picker))
                    .child(SpSettingRow::new(t("sticks-axis-inversion"), invert_group)),
            );

        div()
            .flex_1()
            .min_w(px(380.0))
            .child(self.card_enter(section, usize::from(!is_left), cx))
    }

    /// Page: Sticks & response curves
    pub(crate) fn render_sticks_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());
        let snap = self.selected_snapshot().copied().unwrap_or_default();
        let connected = !self.handles.is_empty();

        let left_card = self.render_stick_card(
            t("sticks-left-title"),
            "ls",
            profile.left_stick,
            snap.raw_left_stick,
            snap.left_stick,
            connected,
            true,
            cx,
        );
        let right_card = self.render_stick_card(
            t("sticks-right-title"),
            "rs",
            profile.right_stick,
            snap.raw_right_stick,
            snap.right_stick,
            connected,
            false,
            cx,
        );

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(color(theme.gray_900))
                                    .child(t("sticks-title")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(color(theme.text_muted))
                                    .child(t("sticks-subtitle")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .child(
                                SpActionButton::new("st-swap-sticks")
                                    .label(t("sticks-swap-lr"))
                                    .small()
                                    .selected(profile.swap_sticks)
                                    .on_click({
                                        let view = view_weak;
                                        move |_, cx| {
                                            let _ = view.update(cx, |this, cx| {
                                                let s = this.config.settings_mut_for(this.edit_mac());
                                                s.swap_sticks = !s.swap_sticks;
                                                this.commit_config(cx);
                                            });
                                        }
                                    }),
                            )
                            .child(self.render_raw_output_toggle(cx)),
                    ),
            )
            .child(div().flex().flex_wrap().gap_4().child(left_card).child(right_card))
    }
}
