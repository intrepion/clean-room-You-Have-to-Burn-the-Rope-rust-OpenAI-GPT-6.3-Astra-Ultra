//! Convenience launcher for switching between compiled adapters at runtime.
pub use bellwake_desktop_core::{Client, Controls, ui};
use ui::{Adapter, Ui};

pub const ADAPTERS: &[Adapter] = &[
    bellwake_desktop_raw::ADAPTER,
    #[cfg(feature = "gpui")]
    bellwake_desktop_gpui::ADAPTER,
    #[cfg(feature = "egui")]
    bellwake_desktop_egui::ADAPTER,
    #[cfg(feature = "slint")]
    bellwake_desktop_slint::ADAPTER,
    #[cfg(feature = "iced")]
    bellwake_desktop_iced::ADAPTER,
];

pub fn run(default_ui: Ui) -> Result<(), Box<dyn std::error::Error>> {
    bellwake_desktop_core::run(default_ui, ADAPTERS)
}
