//! Apps provider — scans the Start Menu and UWP catalog.

pub mod paths;
pub mod start_menu;
pub mod uwp;
pub mod provider;

pub use provider::AppsProvider;
