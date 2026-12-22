//! Home is a presentation component: import actions are handled by its parent.
use super::*;
use crate::components::{
    chrome,
    icons::Icon,
    source_menu::{self, LoadMethod},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub(super) enum ImportAction {
    #[default]
    Clipboard,
    Url,
    File,
    Manual,
    Sample,
}

#[derive(Event)]
pub(super) enum HomePageEvent {
    Import(ImportAction),
}

#[derive(Clone, PartialEq, Props)]
struct HomeActionProps {
    #[prop(default = Icon::Home)]
    icon: Icon,
    label: Prop<SharedString>,
    shortcut: Prop<SharedString>,
}

#[derive(Event)]
enum HomeActionEvent {
    Press,
}

#[component]
fn HomeAction(props: HomeActionProps, cx: Scope<HomeActionEvent>) -> impl IntoElement {
    let icon = props.icon;
    nsh_base::button()
        .test_id(&format!("home-action-{}", icon.glyph().name()))
        .h(px(44.))
        .justify_center()
        .px(px(16.))
        .app_class("hover:bg-secondary")
        .on_press(move || cx.emit(HomeActionEvent::Press))
        .child(
            chrome::row()
                .test_id(&format!("home-action-content-{}", icon.glyph().name()))
                .gap(px(12.))
                .child(
                    nsh_icon::icon(icon.glyph())
                        .text_color(move || rgb(if dark() { 0x79c0ff } else { 0x0550ae })),
                )
                .child(text(props.label).text_size(px(13.)))
                .child(chrome::spacer())
                .child(chrome::stat(props.shortcut)),
        )
}

#[component]
pub(super) fn HomePage(cx: Scope<HomePageEvent>) -> impl IntoElement {
    let apple = apple_keys();
    let mut imports = view()
        .w(px(440.))
        .max_w(percentage(100.))
        .rounded(px(8.))
        .border_1()
        .border_color(chrome::border)
        .overflow_hidden();
    let actions = [
        (
            Icon::Clipboard,
            crate::i18n::ui_tr!("Paste JSON") as fn() -> SharedString,
            "⌘⇧V",
            "Ctrl+Shift+V",
            ImportAction::Clipboard,
        ),
        (
            Icon::Globe,
            crate::i18n::ui_tr!("Fetch from URL"),
            "⌘L",
            "Ctrl+L",
            ImportAction::Url,
        ),
        (
            Icon::File,
            crate::i18n::ui_tr!("Open file"),
            "⌘O",
            "Ctrl+O",
            ImportAction::File,
        ),
        (
            Icon::Pencil,
            crate::i18n::ui_tr!("Manual input"),
            "⌘I",
            "Ctrl+I",
            ImportAction::Manual,
        ),
        (
            Icon::Sample,
            crate::i18n::ui_tr!("Sample document"),
            "⌘⇧S",
            "Ctrl+Shift+S",
            ImportAction::Sample,
        ),
    ];
    for (index, (icon, label, mac, other, action)) in actions.into_iter().enumerate() {
        if index != 0 {
            imports = imports.child(separator());
        }
        imports = imports.child(
            home_action()
                .icon(icon)
                .label(label)
                .shortcut(if apple { mac } else { other })
                .on_press(move || cx.emit(HomePageEvent::Import(action))),
        );
    }
    view()
        .test_id("home-page")
        .bg(chrome::background)
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .px(px(24.))
        .gap(px(24.))
        .child(
            image(nsh_core::element::ImageSrc::svg_markup(include_str!(
                "../../../resources/icon.svg"
            )))
            .w(px(96.))
            .h(px(96.)),
        )
        .child(imports)
}

/// Application operations live outside the presentational HomePage.
pub(super) fn import(app: HJsonApp, action: ImportAction) {
    match action {
        ImportAction::Clipboard => source_menu::load(app, LoadMethod::Clipboard, None),
        ImportAction::Url => source_menu::open_input(app, None, true),
        ImportAction::File => source_menu::load(app, LoadMethod::PickFile, None),
        ImportAction::Manual => source_menu::open_input(app, None, false),
        ImportAction::Sample => source_menu::load(app, LoadMethod::Sample, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[component]
    fn ActionHarness() -> impl IntoElement {
        let label = signal(SharedString::from("Before"));
        let presses = signal(0u32);
        view()
            .child(
                home_action()
                    .icon(Icon::Sample)
                    .label(label)
                    .shortcut("Ctrl+S")
                    .on_press(move || presses.update(|count| *count += 1)),
            )
            .child(
                nsh_base::button()
                    .test_id("change-label")
                    .on_press(move || label.set("After".into()))
                    .child(text("Change")),
            )
            .child(text(move || format!("Presses: {}", presses.get())))
    }

    #[test]
    fn home_action_binds_props_and_emits_without_application_context() {
        let mut app =
            nsh_testing::Headless::start(nsh_engine::EngineConfig::new(nsh_engine::Root::of::<
                ActionHarness,
            >()))
            .unwrap();
        app.wait_for_within("text:Before", Duration::from_secs(3))
            .unwrap();
        let button = app.screen().id("id:home-action-braces").unwrap();
        app.press("id:change-label").unwrap();
        app.wait_for_within("text:After", Duration::from_secs(3))
            .unwrap();
        assert_eq!(button, app.screen().id("id:home-action-braces").unwrap());
        app.press("id:home-action-braces").unwrap();
        app.wait_for_within("text:Presses: 1", Duration::from_secs(3))
            .unwrap();
    }

    #[component]
    fn HomeHarness() -> impl IntoElement {
        let action = signal(SharedString::from("None"));
        view()
            .flex_1()
            .min_h_0()
            .child(home_page().on_import(move |event: &ImportAction| {
                action.set(format!("Action: {event:?}").into());
            }))
            .child(text(action))
    }

    #[test]
    fn home_page_only_emits_import_intents() {
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(
            nsh_engine::Root::of::<HomeHarness>().translations(crate::i18n::translations()),
        ))
        .unwrap();
        app.wait_for_within("id:home-action-clipboard", Duration::from_secs(3))
            .unwrap();
        for (selector, action) in [
            ("id:home-action-clipboard", "Clipboard"),
            ("id:home-action-globe", "Url"),
            ("id:home-action-file-braces", "File"),
            ("id:home-action-pencil", "Manual"),
            ("id:home-action-braces", "Sample"),
        ] {
            app.press(selector).unwrap();
            app.wait_for_within(&format!("text:Action: {action}"), Duration::from_secs(3))
                .unwrap();
        }
        assert_eq!(app.screen().count("id:home-page").unwrap(), 1);
    }
}

fn separator() -> View {
    view().h(px(1.)).bg(chrome::border)
}
