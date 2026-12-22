//! HJson — a native JSON viewer built with NSH.
pub mod app;
pub mod components;
pub mod document;
pub mod error;
pub mod i18n;
pub mod json_model;
pub mod syntax;
pub mod views;

use nsh_core::prelude::*;

#[native_module("hjson/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// The application's pure Rust NSH root.
#[component]
pub fn App() -> impl IntoElement {
    app::root()
}
