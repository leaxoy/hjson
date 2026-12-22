//! Reusable UI components shared by the application views.
//!
//! Use `#[component]` plus `#[derive(Props)]` for independent UI units.
//! Mutable inputs use `Prop<T>`; local drafts use signals and output is an
//! `Event` emitted through `Scope`. Only app/page containers read context.
//! Layout and typed base-control configuration stay ordinary functions;
//! they intentionally preserve the original control's builder API.

pub mod chrome;
pub mod icons;
pub mod json_text;
pub mod json_tree;
pub mod source_menu;
