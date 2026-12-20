//! DSMaster-scoped Adobe Spectrum-inspired GPUI primitives.
//!
//! All interactive primitives derive [`gpui::IntoElement`] / [`gpui::RenderOnce`], read
//! [`crate::ui::theme::Theme`] automatically via [`crate::ui::theme::Theme::of`], and include
//! full keyboard accessibility (keyed [`gpui::FocusHandle`], tab stops, focus rings, Space/Enter
//! activation, Arrow-key navigation, and Escape dismissal).

#![allow(dead_code, unused_imports)]

mod action_button;
mod button;
mod color;
pub(crate) mod focus;
mod layout;
pub(crate) mod motion;
mod nav;
mod picker;
mod segmented;
mod slider;
mod status;
mod switch;
mod tabs;

pub use action_button::{SpActionButton, SpActionGroup};
pub use button::{ButtonVariant, ControlSize, SpButton};
pub use color::{ColorSliderTrack, SpColorArea, SpColorPreview, SpColorSlider, SpSwatch};
pub use focus::FocusGate;
pub use layout::{SpDivider, SpListRow, SpSection, SpSettingRow};
pub use motion::MotionPrefs;
pub use nav::SpNavItem;
pub use picker::SpPicker;
pub use segmented::SpSegmentedControl;
pub use slider::SpSlider;
pub use status::{SpInlineAlert, SpStatusLight, StatusTone};
pub use switch::SpSwitch;
pub use tabs::{SpTabItem, SpTabs};
