#![doc = include_str!("../README.md")]
#![deny(missing_docs)]
#![allow(clippy::type_complexity)] // Not useful, GPUI makes heavy use of callbacks
#![allow(clippy::collapsible_else_if)] // False positives in platform specific code
#![allow(unused_mut)] // False positives in platform specific code

extern crate self as gpui;

#[macro_use]
mod action;
mod app;

mod arena;
mod asset_cache;
mod assets;
mod bounds_tree;
mod color;
/// The default colors used by GPUI.
pub mod colors;
mod element;
mod elements;
mod executor;
mod geometry;
mod global;
mod input;
mod inspector;
mod interactive;
mod key_dispatch;
mod keymap;
mod path_builder;
mod platform;
pub mod prelude;
mod scene;
mod shared_string;
mod shared_uri;
mod style;
mod styled;
mod subscription;
mod svg_renderer;
mod tab_stop;
mod taffy;
#[cfg(any(test, feature = "test-support"))]
pub mod test;
mod text_system;
mod util;
mod view;
mod window;

#[cfg(doc)]
pub mod _ownership_and_data_flow;

/// Do not touch, here be dragons for use by gpui_macros and such.
#[doc(hidden)]
pub mod private {
    pub use anyhow;
    pub use inventory;
    pub use schemars;
    pub use serde;
    pub use serde_json;
}

mod seal {
    /// A mechanism for restricting implementations of a trait to only those in GPUI.
    /// See: <https://predr.ag/blog/definitive-guide-to-sealed-traits-in-rust/>
    pub trait Sealed {}
}

pub use action::*;
pub use anyhow::Result;
pub use app::*;
pub(crate) use arena::*;
pub use asset_cache::*;
pub use assets::*;
pub use color::*;
pub use ctor::ctor;
pub use element::*;
pub use elements::*;
pub use executor::*;
pub use geometry::*;
pub use global::*;
pub use gpui_macros::{AppContext, IntoElement, Render, VisualContext, register_action, test};
pub use http_client;
pub use input::*;
pub use inspector::*;
pub use interactive::*;
use key_dispatch::*;
pub use keymap::*;
pub use path_builder::*;
pub use platform::*;
pub use refineable::*;
pub use scene::*;
pub use shared_string::*;
pub use shared_uri::*;
pub use smol::Timer;
pub use style::*;
pub use styled::*;
pub use subscription::*;
use svg_renderer::*;
pub(crate) use tab_stop::*;
pub use taffy::{AvailableSpace, LayoutId};
#[cfg(any(test, feature = "test-support"))]
pub use test::*;
pub use text_system::*;
#[cfg(any(test, feature = "test-support"))]
pub use util::smol_timeout;
pub use util::{FutureExt, Timeout, arc_cow::ArcCow};
pub use view::*;
pub use window::*;

use std::{any::Any, borrow::BorrowMut, future::Future};
use taffy::TaffyLayoutEngine;

/// The context trait, allows the different contexts in GPUI to be used
/// interchangeably for certain operations.
pub trait AppContext {
    /// The result type for this context, used for async contexts that
    /// can't hold a direct reference to the application context.
    type Result<T>;

    /// Create a new entity in the app context.
    #[expect(
        clippy::wrong_self_convention,
        reason = "`App::new` is an ubiquitous function for creating entities"
    )]
    fn new<T: 'static>(
        &mut self,
        build_entity: impl FnOnce(&mut Context<T>) -> T,
    ) -> Self::Result<Entity<T>>;

    /// Reserve a slot for a entity to be inserted later.
    /// The returned [Reservation] allows you to obtain the [EntityId] for the future entity.
    fn reserve_entity<T: 'static>(&mut self) -> Self::Result<Reservation<T>>;

    /// Insert a new entity in the app context based on a [Reservation] previously obtained from [`reserve_entity`].
    ///
    /// [`reserve_entity`]: Self::reserve_entity
    fn insert_entity<T: 'static>(
        &mut self,
        reservation: Reservation<T>,
        build_entity: impl FnOnce(&mut Context<T>) -> T,
    ) -> Self::Result<Entity<T>>;

    /// Update a entity in the app context.
    fn update_entity<T, R>(
        &mut self,
        handle: &Entity<T>,
        update: impl FnOnce(&mut T, &mut Context<T>) -> R,
    ) -> Self::Result<R>
    where
        T: 'static;

    /// Update a entity in the app context.
    fn as_mut<'a, T>(&'a mut self, handle: &Entity<T>) -> Self::Result<GpuiBorrow<'a, T>>
    where
        T: 'static;

    /// Read a entity from the app context.
    fn read_entity<T, R>(
        &self,
        handle: &Entity<T>,
        read: impl FnOnce(&T, &App) -> R,
    ) -> Self::Result<R>
    where
        T: 'static;

    /// Update a window for the given handle.
    fn update_window<T, F>(&mut self, window: AnyWindowHandle, f: F) -> Result<T>
    where
        F: FnOnce(AnyView, &mut Window, &mut App) -> T;

    /// Read a window off of the application context.
    fn read_window<T, R>(
        &self,
        window: &WindowHandle<T>,
        read: impl FnOnce(Entity<T>, &App) -> R,
    ) -> Result<R>
    where
        T: 'static;

    /// Spawn a future on a background thread
    fn background_spawn<R>(&self, future: impl Future<Output = R> + Send + 'static) -> Task<R>
    where
        R: Send + 'static;

    /// Read a global from this app context
    fn read_global<G, R>(&self, callback: impl FnOnce(&G, &App) -> R) -> Self::Result<R>
    where
        G: Global;
}

/// Returned by [Context::reserve_entity] to later be passed to [Context::insert_entity].
/// Allows you to obtain the [EntityId] for a entity before it is created.
pub struct Reservation<T>(pub(crate) Slot<T>);

impl<T: 'static> Reservation<T> {
    /// Returns the [EntityId] that will be associated with the entity once it is inserted.
    pub fn entity_id(&self) -> EntityId {
        self.0.entity_id()
    }
}

/// This trait is used for the different visual contexts in GPUI that
/// require a window to be present.
pub trait VisualContext: AppContext {
    /// Returns the handle of the window associated with this context.
    fn window_handle(&self) -> AnyWindowHandle;

    /// Update a view with the given callback
    fn update_window_entity<T: 'static, R>(
        &mut self,
        entity: &Entity<T>,
        update: impl FnOnce(&mut T, &mut Window, &mut Context<T>) -> R,
    ) -> Self::Result<R>;

    /// Create a new entity, with access to `Window`.
    fn new_window_entity<T: 'static>(
        &mut self,
        build_entity: impl FnOnce(&mut Window, &mut Context<T>) -> T,
    ) -> Self::Result<Entity<T>>;

    /// Replace the root view of a window with a new view.
    fn replace_root_view<V>(
        &mut self,
        build_view: impl FnOnce(&mut Window, &mut Context<V>) -> V,
    ) -> Self::Result<Entity<V>>
    where
        V: 'static + Render;

    /// Focus a entity in the window, if it implements the [`Focusable`] trait.
    fn focus<V>(&mut self, entity: &Entity<V>) -> Self::Result<()>
    where
        V: Focusable;
}

/// A trait for tying together the types of a GPUI entity and the events it can
/// emit.
pub trait EventEmitter<E: Any>: 'static {}

/// A helper trait for auto-implementing certain methods on contexts that
/// can be used interchangeably.
pub trait BorrowAppContext {
    /// Set a global value on the context.
    fn set_global<T: Global>(&mut self, global: T);
    /// Updates the global state of the given type.
    fn update_global<G, R>(&mut self, f: impl FnOnce(&mut G, &mut Self) -> R) -> R
    where
        G: Global;
    /// Updates the global state of the given type, creating a default if it didn't exist before.
    fn update_default_global<G, R>(&mut self, f: impl FnOnce(&mut G, &mut Self) -> R) -> R
    where
        G: Global + Default;
}

impl<C> BorrowAppContext for C
where
    C: BorrowMut<App>,
{
    fn set_global<G: Global>(&mut self, global: G) {
        self.borrow_mut().set_global(global)
    }

    #[track_caller]
    fn update_global<G, R>(&mut self, f: impl FnOnce(&mut G, &mut Self) -> R) -> R
    where
        G: Global,
    {
        let mut global = self.borrow_mut().lease_global::<G>();
        let result = f(&mut global, self);
        self.borrow_mut().end_global_lease(global);
        result
    }

    fn update_default_global<G, R>(&mut self, f: impl FnOnce(&mut G, &mut Self) -> R) -> R
    where
        G: Global + Default,
    {
        self.borrow_mut().default_global::<G>();
        self.update_global(f)
    }
}

/// A flatten equivalent for anyhow `Result`s.
pub trait Flatten<T> {
    /// Convert this type into a simple `Result<T>`.
    fn flatten(self) -> Result<T>;
}

impl<T> Flatten<T> for Result<Result<T>> {
    fn flatten(self) -> Result<T> {
        self?
    }
}

impl<T> Flatten<T> for Result<T> {
    fn flatten(self) -> Result<T> {
        self
    }
}

/// Information about the GPU GPUI is running on.
#[derive(Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct GpuSpecs {
    /// Whether the GPU is really a fake (like `llvmpipe`) running on the CPU.
    pub is_software_emulated: bool,
    /// The name of the device, as reported by Vulkan.
    pub device_name: String,
    /// The name of the driver, as reported by Vulkan.
    pub driver_name: String,
    /// Further information about the driver, as reported by Vulkan.
    pub driver_info: String,
}

mod dsmaster_linux_ext {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    static QUIT_ON_LAST_WINDOW_CLOSED: AtomicBool = AtomicBool::new(true);
    static PENDING_ACTIVATION_TOKEN: Mutex<Option<String>> = Mutex::new(None);
    static WINDOW_ICON_RGBA: Mutex<Vec<(u32, u32, Vec<u8>)>> = Mutex::new(Vec::new());
    static LAST_EVDEV_KEYCODE: AtomicU32 = AtomicU32::new(0);
    static NEXT_POPUP_PLACEMENT: Mutex<Option<LinuxPopupPlacement>> = Mutex::new(None);
    static WAYLAND_OUTPUT_SCALES: Mutex<Vec<(i32, i32, i32, i32, f32)>> = Mutex::new(Vec::new());

    /// Anchor corner and margins (in logical pixels) for a Linux Wayland layer-shell popup.
    #[derive(Debug, Clone, Copy)]
    pub struct LinuxPopupPlacement {
        /// Anchor to the top edge (`true`) or bottom edge (`false`) of the output.
        pub anchor_top: bool,
        /// Anchor to the right edge (`true`) or left edge (`false`) of the output.
        pub anchor_right: bool,
        /// Horizontal margin from the anchored side edge, in logical pixels.
        pub margin_x: i32,
        /// Vertical margin from the anchored top/bottom edge (outside panel exclusive zone), in logical pixels.
        pub margin_y: i32,
    }

    /// Controls whether the Linux event loop stops automatically when the last window closes.
    ///
    /// Set to `false` for tray-backed apps that close and recreate their main window on Wayland
    /// or X11 while staying alive in the background.
    pub fn linux_set_quit_on_last_window_closed(quit: bool) {
        QUIT_ON_LAST_WINDOW_CLOSED.store(quit, Ordering::Release);
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn linux_quit_on_last_window_closed() -> bool {
        QUIT_ON_LAST_WINDOW_CLOSED.load(Ordering::Acquire)
    }

    /// Supplies an external Wayland `xdg_activation_v1` token (e.g. from a StatusNotifierItem
    /// click or a second-instance launch) to be consumed by the next window open or activation.
    pub fn linux_set_activation_token(token: String) {
        if let Ok(mut guard) = PENDING_ACTIVATION_TOKEN.lock() {
            *guard = (!token.is_empty()).then_some(token);
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn linux_take_activation_token() -> Option<String> {
        PENDING_ACTIVATION_TOKEN.lock().ok()?.take()
    }

    /// Sets default RGBA8 icon frames `(width, height, straight_rgba8)` applied to Wayland
    /// toplevel windows via `xdg-toplevel-icon-v1` when supported by the compositor.
    pub fn linux_set_window_icon_rgba(icons: Vec<(u32, u32, Vec<u8>)>) {
        if let Ok(mut guard) = WINDOW_ICON_RGBA.lock() {
            *guard = icons;
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn linux_window_icon_rgba() -> Vec<(u32, u32, Vec<u8>)> {
        WINDOW_ICON_RGBA
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn linux_record_evdev_keycode(code: u32) {
        LAST_EVDEV_KEYCODE.store(code, Ordering::Release);
    }

    /// Returns the Linux evdev keycode of the most recently dispatched `KeyDownEvent` (`0` if
    /// none or on non-Linux platforms).
    pub fn linux_last_evdev_keycode() -> u32 {
        LAST_EVDEV_KEYCODE.load(Ordering::Acquire)
    }

    /// Configures anchor corner and margins for the next Linux Wayland `WindowKind::PopUp`
    /// layer-shell surface.
    pub fn linux_set_next_popup_placement(placement: LinuxPopupPlacement) {
        if let Ok(mut guard) = NEXT_POPUP_PLACEMENT.lock() {
            *guard = Some(placement);
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn linux_take_next_popup_placement() -> Option<LinuxPopupPlacement> {
        NEXT_POPUP_PLACEMENT.lock().ok()?.take()
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn linux_set_wayland_output_scales(scales: Vec<(i32, i32, i32, i32, f32)>) {
        if let Ok(mut guard) = WAYLAND_OUTPUT_SCALES.lock() {
            *guard = scales;
        }
    }

    /// Returns `(logical_x, logical_y, logical_w, logical_h, scale)` for every known Wayland
    /// output (using exact fractional scale `sqrt(phys_area / logical_area)` when available).
    pub fn linux_wayland_output_scales() -> Vec<(i32, i32, i32, i32, f32)> {
        WAYLAND_OUTPUT_SCALES
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

pub use dsmaster_linux_ext::{
    LinuxPopupPlacement, linux_last_evdev_keycode, linux_set_activation_token,
    linux_set_next_popup_placement, linux_set_quit_on_last_window_closed,
    linux_set_window_icon_rgba, linux_wayland_output_scales,
};
#[cfg(target_os = "linux")]
pub(crate) use dsmaster_linux_ext::{
    linux_quit_on_last_window_closed, linux_record_evdev_keycode, linux_set_wayland_output_scales,
    linux_take_activation_token, linux_take_next_popup_placement, linux_window_icon_rgba,
};
