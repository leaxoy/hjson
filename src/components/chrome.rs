//! Compact native-workbench chrome, shared by document and comparison panes.
//!
//! These helpers configure NSH's existing controls and preserve their typed
//! builders; independent application UI belongs in `#[component]` views.
use super::icons::{self, Icon};

use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

/// One application policy, not an inherited effect on every child control.
/// macOS hosts choose native Liquid Glass where available, with blur on older
/// versions. Unsupported desktop backends keep the original opaque surface.
pub(crate) fn glass_enabled() -> bool {
    let enabled = crate::views::settings::settings().with(|s| s.liquid_glass);
    enabled && os() == nsh_core::platform::Os::MacOs
}

pub(crate) fn window_background() -> Rgba {
    if glass_enabled() {
        rgba(0x00000000)
    } else {
        background()
    }
}

pub(crate) fn inactive_tab_background() -> Rgba {
    if glass_enabled() {
        rgba(0x00000000)
    } else {
        bar_background()
    }
}

fn surface_style(style: StyleRefinement) -> StyleRefinement {
    if glass_enabled() {
        style
            .glass_effect(nsh_core::GlassEffect::Regular)
            .backdrop_blur(px(20.))
            .bg(if dark() {
                rgba(0x20212428)
            } else {
                rgba(0xffffff20)
            })
    } else {
        style
            .glass_effect(nsh_core::GlassEffect::None)
            .backdrop_blur(px(0.))
            .bg(bar_background())
    }
}

/// Shared surfaces opt in once; descendants do not each get their own glass.
pub(crate) trait ChromeSurface: Styled {
    fn chrome_surface(self) -> Self {
        self.style_with(surface_style)
    }

    /// Text-heavy navigation needs a stable, high-opacity tint over the glass.
    fn readable_surface(self) -> Self {
        self.chrome_surface().bg(move || {
            if glass_enabled() {
                if dark() {
                    rgba(0x292b2ee6)
                } else {
                    rgba(0xf5f5f5e6)
                }
            } else {
                bar_background()
            }
        })
    }

    fn inherited_surface(self) -> Self {
        self.style_with(|s| {
            s.glass_effect(nsh_core::GlassEffect::None)
                .backdrop_blur(px(0.))
                .bg(rgba(0x00000000))
        })
    }
}

impl<T: Styled> ChromeSurface for T {}

pub fn background() -> Rgba {
    if dark() { rgb(0x202124) } else { rgb(0xffffff) }
}

pub fn foreground() -> Rgba {
    if dark() { rgb(0xe8e8e8) } else { rgb(0x171717) }
}

pub fn muted() -> Rgba {
    if dark() { rgb(0x9b9da0) } else { rgb(0x777777) }
}

pub fn border() -> Rgba {
    if dark() { rgb(0x37393c) } else { rgb(0xe3e3e3) }
}

pub fn bar_background() -> Rgba {
    if dark() { rgb(0x292b2e) } else { rgb(0xf5f5f5) }
}

pub fn hover_background() -> Rgba {
    if dark() { rgb(0x3b3d40) } else { rgb(0xededed) }
}

pub fn selected_background() -> Rgba {
    if dark() { rgb(0x4a4d51) } else { rgb(0xd9d9d9) }
}

pub fn button(label: impl IntoReactive<SharedString>, action: impl Fn() + 'static) -> AnyElement {
    nsh_base::button()
        .px_3()
        .h(px(28.))
        .rounded(px(5.))
        .items_center()
        .justify_center()
        .bg(bar_background)
        .border_1()
        .border_color(border)
        .app_class("hover:bg-secondary")
        .on_press(action)
        .child(text(label).text_size(px(12.)))
        .into_element()
}

pub fn icon_button(
    kind: Icon,
    label: impl IntoReactive<SharedString>,
    selected: impl Fn() -> bool + 'static,
    action: impl Fn() + 'static,
) -> nsh_base::ButtonElement {
    let label = label.into_reactive();
    let name = label.clone();
    let selected = computed(selected);
    nsh_base::button()
        .selected(selected)
        .w(px(26.))
        .h(px(26.))
        .flex_shrink_0()
        .rounded(px(5.))
        .items_center()
        .justify_center()
        .bg(move || {
            if selected.get() {
                selected_background()
            } else {
                rgba(0x00000000)
            }
        })
        .app_class("hover:bg-secondary")
        .accessibility_label(move || Some(name.get()))
        .tooltip(
            nsh_base::tooltip()
                .px_2()
                .py_1()
                .rounded_md()
                .chrome_surface()
                .border_1()
                .border_color(border)
                .child(text(label).text_size(px(12.)))
                .into_element(),
        )
        .on_press(action)
        .child(icons::icon(kind))
}

pub fn icon_toggle(
    kind: Icon,
    label: impl IntoReactive<SharedString>,
    pressed: impl Fn() -> bool + 'static,
    action: impl Fn() + 'static,
) -> nsh_base::ToggleElement {
    let label = label.into_reactive();
    let name = label.clone();
    let pressed = computed(pressed);
    nsh_base::toggle()
        .pressed(pressed)
        .w(px(26.))
        .h(px(26.))
        .flex_shrink_0()
        .rounded(px(5.))
        .items_center()
        .justify_center()
        .bg(move || {
            if pressed.get() {
                selected_background()
            } else {
                rgba(0x00000000)
            }
        })
        .app_class("hover:bg-secondary")
        .accessibility_label(move || Some(name.get()))
        .tooltip(
            nsh_base::tooltip()
                .px_2()
                .py_1()
                .rounded_md()
                .chrome_surface()
                .border_1()
                .border_color(border)
                .child(text(label).text_size(px(12.)))
                .into_element(),
        )
        .on_change(move |_: &bool| action())
        .child(icons::icon(kind))
}

pub fn row() -> View {
    view().flex_row().items_center().gap(px(6.))
}

pub fn spacer() -> View {
    view().flex_1().min_w_0()
}

pub fn strip() -> nsh_base::ToolbarElement {
    nsh_base::toolbar()
        .items_center()
        .gap(px(6.))
        .h(px(32.))
        .px(px(12.))
        .flex_shrink_0()
        .border_b_1()
        .border_color(border)
        .chrome_surface()
        .text_size(px(12.))
}

pub fn stat(message: impl IntoReactive<SharedString>) -> Text {
    text(message)
        .text_size(px(12.))
        .text_color(muted)
        .truncate()
}

pub fn status(message: impl IntoReactive<SharedString>) -> AnyElement {
    row()
        .h(px(28.))
        .px(px(12.))
        .flex_shrink_0()
        .border_t_1()
        .border_color(border)
        .chrome_surface()
        .child(stat(message))
        .into_element()
}

pub fn field(value: Signal<String>, placeholder: impl Into<SharedString>) -> Input {
    nsh_base::input()
        .value(move || value.get())
        .placeholder(placeholder.into().to_string())
        .on_change(move |v: &str| value.set(v.to_owned()))
        .px_2()
        .h(px(26.))
        .border_1()
        .rounded(px(5.))
        .border_color(border)
        .bg(background)
        .text_size(px(12.))
}

pub fn checkbox(checked: impl Fn() -> bool + 'static) -> nsh_base::CheckboxElement {
    let checked = computed(checked);
    nsh_base::checkbox()
        .checked(checked)
        .flex_row()
        .items_center()
        .gap_2()
        .py_1()
        .indicator_style(|s| {
            s.size(px(16.))
                .rounded(px(3.))
                .border_1()
                .items_center()
                .justify_center()
        })
        .indicator_class("border-input checked:bg-primary checked:border-primary")
        .indicator(
            icons::icon(Icon::Check)
                .size(px(12.))
                .text_color(move || nsh_base::theme().primary_foreground)
                .style_when(move || !checked.get(), |s| s.opacity(0.)),
        )
}

pub fn empty(title: impl Into<SharedString>) -> AnyElement {
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .child(stat(title.into()))
        .into_element()
}

#[cfg(test)]
mod glass_tests {
    use super::*;
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
        time::Duration,
    };

    #[component]
    fn GlassTestApp() -> impl IntoElement {
        let root = crate::app::root();
        let prefs = crate::views::settings::settings();
        prefs.update(|s| s.liquid_glass = true);
        for (key, appearance) in [
            ("alt+d", nsh_core::platform::Appearance::Dark),
            ("alt+l", nsh_core::platform::Appearance::Light),
        ] {
            on_key(key, move |_| set_color_scheme(appearance));
        }
        on_key("alt+g", move |_| {
            prefs.update(|s| s.liquid_glass = !s.liquid_glass)
        });
        root
    }

    #[test]
    fn glass_policy_updates_all_chrome_without_remounting_or_blurring_json() {
        use nsh_core::MountItem;
        let mut config = nsh_engine::EngineConfig::new(
            nsh_engine::Root::of::<GlassTestApp>().translations(crate::i18n::translations()),
        );
        config.environment.os = nsh_core::platform::Os::MacOs;
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        config.viewport = size(px(1280.), px(860.));
        let mut app = nsh_testing::Headless::start(config).unwrap();
        let styles = Arc::new(Mutex::new(HashMap::new()));
        let observed = styles.clone();
        app.observe(move |_, batch| {
            let mut styles = observed.lock().unwrap();
            for item in &batch.items {
                if let MountItem::ViewStyle { id, style } = item {
                    styles.insert(*id, style.clone());
                }
            }
        });
        app.set_clipboard(Some(r#"{"nested":{"target":42},"other":1}"#.into()));
        app.wait_for_within("id:home-action-clipboard", Duration::from_secs(3))
            .unwrap();
        app.press("id:home-action-clipboard").unwrap();
        app.wait_for_within("id:doc-editor", Duration::from_secs(3))
            .unwrap();
        app.press("role:treeitem[/^nested:/]").unwrap();
        let editor = app.screen().id("id:doc-editor").unwrap();
        app.press("id:toggle-history").unwrap();
        app.press("id:settings-button").unwrap();
        app.wait_for_within("id:settings-liquid-glass", Duration::from_secs(3))
            .unwrap();
        let settings_attributes = app
            .screen()
            .commands()
            .iter()
            .find_map(|(_, command)| {
                if let nsh_core::Command::Desktop(command) = command
                    && let nsh_core::desktop::DesktopCommand::OpenWindow(window) = command.as_ref()
                    && window.options.id == "settings"
                {
                    Some(&window.options.attributes)
                } else {
                    None
                }
            })
            .expect("settings native window creation");
        assert_eq!(
            settings_attributes.transparent,
            Some(false),
            "settings titlebar must not reveal the document behind it"
        );
        let surfaces = [
            "id:tab-bar",
            "id:raw-toolbar",
            "id:tree-toolbar",
            "id:history-panel",
            "id:doc-status",
            "id:settings-sections",
        ];
        let ids: Vec<_> = surfaces
            .iter()
            .map(|s| app.screen().id(s).unwrap())
            .collect();
        let before: Vec<_> = surfaces
            .iter()
            .map(|s| app.screen().layout(s).unwrap().unwrap().bounds)
            .collect();
        // Toggle the signal only, avoiding writes to the user's preference file.
        for enabled in [false, true, false, true] {
            app.press_key("alt+g").unwrap();
            assert_eq!(
                app.screen()
                    .accessibility(Some("id:settings-liquid-glass"))
                    .unwrap()
                    .unwrap()
                    .checked,
                Some(if enabled {
                    nsh_core::Checked::True
                } else {
                    nsh_core::Checked::False
                })
            );
            let navigation = app
                .screen()
                .view_style("id:settings-sections")
                .unwrap()
                .unwrap();
            assert!(
                navigation.background_color.unwrap() & 0xff >= 0xe6,
                "settings navigation must obscure distracting content"
            );
            let styles = styles.lock().unwrap();
            for id in &ids {
                let style = styles.get(id).expect("reactive surface style");
                assert_eq!(
                    style.glass_effect,
                    if enabled {
                        nsh_core::GlassEffect::Regular
                    } else {
                        nsh_core::GlassEffect::None
                    }
                );
                let filters = style
                    .effects
                    .as_ref()
                    .map(|e| e.backdrop_filters.as_slice())
                    .unwrap_or(&[]);
                assert!(filters.iter().any(|f| matches!(f, nsh_core::Filter::Blur(radius) if radius.0 == if enabled {20.} else {0.})));
            }
            drop(styles);
            for (selector, bounds) in surfaces.iter().zip(&before) {
                assert_eq!(
                    app.screen().layout(selector).unwrap().unwrap().bounds,
                    *bounds
                );
            }
            assert_eq!(app.screen().id("id:doc-editor").unwrap(), editor);
            for selector in [
                "id:settings-hub",
                "id:settings-content",
                "id:doc-editor",
                "id:json-tree",
            ] {
                let color = app
                    .screen()
                    .view_style(selector)
                    .unwrap()
                    .unwrap()
                    .background_color
                    .unwrap();
                assert_eq!(color & 0xff, 0xff, "{selector} must be opaque");
            }
        }
        for key in ["alt+d", "alt+l"] {
            app.press_key(key).unwrap();
            let color = app
                .screen()
                .view_style("id:settings-sections")
                .unwrap()
                .unwrap()
                .background_color
                .unwrap();
            assert_eq!(color & 0xff, 0xe6);
            let color = app
                .screen()
                .view_style("id:settings-hub")
                .unwrap()
                .unwrap()
                .background_color
                .unwrap();
            assert_eq!(color & 0xff, 0xff);
        }
        app.set_environment("Windows fallback", |e| {
            e.os = nsh_core::platform::Os::Windows
        })
        .unwrap();
        // OS is immutable/non-reactive in NSH; refresh policy after changing
        // the test host, rather than expecting a real device to change OS.
        app.press_key("alt+g").unwrap();
        app.press_key("alt+g").unwrap();
        for id in &ids {
            assert_eq!(
                styles.lock().unwrap().get(id).unwrap().glass_effect,
                nsh_core::GlassEffect::None
            );
        }
        app.set_environment("macOS glass", |e| e.os = nsh_core::platform::Os::MacOs)
            .unwrap();
        app.press_key("alt+g").unwrap();
        app.press_key("alt+g").unwrap();
        for id in &ids {
            assert_eq!(
                styles.lock().unwrap().get(id).unwrap().glass_effect,
                nsh_core::GlassEffect::Regular
            );
        }
        app.press_key("escape").unwrap();
        app.press("id:doc-copy").unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap(),
            serde_json::json!({"nested":{"target":42},"other":1})
        );
        assert!(
            app.screen()
                .accessibility(Some("role:treeitem[/^nested:/]"))
                .unwrap()
                .unwrap()
                .selected
        );
    }
}
