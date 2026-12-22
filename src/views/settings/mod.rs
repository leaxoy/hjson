//! Settings retain their existing schema; the UI follows the original grouped hub.
mod codec;
mod fonts;
mod model;
mod runtime;

use crate::components::{
    chrome,
    icons::{self, Icon},
};

use chrome::ChromeSurface;
pub(crate) use model::{Appearance, Settings};

use nsh_core::prelude::*;
pub(crate) use runtime::{init, reset_zoom, settings, update_settings, zoom_in, zoom_out};

type SettingLabels = (fn() -> SharedString, fn() -> SharedString);

fn option_menu(
    label: impl IntoReactive<SharedString>,
    options: impl Fn() -> Vec<nsh_core::element::desktop::MenuItem> + 'static,
) -> AnyElement {
    chrome::button(label, move || {
        drop(nsh_core::element::desktop::popup_menu(options()))
    })
}

#[derive(Clone, PartialEq, Props)]
struct SettingRowProps {
    title: Prop<SharedString>,
    description: Prop<SharedString>,
    control: Option<Slot>,
}

/// Shared settings layout with explicit reactive labels and a control slot.
#[component]
fn SettingRow(props: SettingRowProps) -> impl IntoElement {
    chrome::row()
        .items_center()
        .gap(px(20.))
        .py(px(14.))
        .border_b_1()
        .border_color(chrome::border)
        .child(
            view()
                .gap(px(4.))
                .flex_1()
                .min_w_0()
                .child(
                    text(props.title)
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(
                    text(props.description)
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(chrome::muted)
                        .number_of_lines(3),
                ),
        )
        .child(view().w(px(180.)).slot(props.control, |slot| slot))
}

#[component]
pub(crate) fn SettingsWindow() -> impl IntoElement {
    let app = crate::app::context();
    use nsh_core::element::desktop::{current_window, window};
    window()
        .id("settings")
        .kind(nsh_core::desktop::WindowKind::Dialog)
        .parent("main")
        .title(move || crate::tr!("settings.title").to_string())
        .default_size(size(px(620.), px(560.)))
        .attributes({
            let mut attributes = nsh_core::desktop::WindowAttributes::default();
            // Preferences must never expose document text through native chrome.
            attributes.transparent = Some(false);
            attributes.resizable = Some(false);
            attributes
        })
        .open(move || app.settings_open.get())
        .on_open_change(move |event| {
            app.settings_open.set(event.open);
            if !event.open {
                app.settings_window.set(None);
            }
        })
        .content(move || {
            let window = current_window();
            app.settings_window.set(Some(window.clone()));
            on_key("mod+,", move |_| app.open_settings());
            on_key("mod+w", move |_| app.settings_open.set(false));
            settings_panel()
        })
}

#[component]
fn SettingsPanel() -> impl IntoElement {
    let page = signal(0u32);
    let mut navigation = nsh_base::tabs()
        .test_id("settings-sections")
        .orientation(nsh_core::geometry::Axis::Vertical)
        .accessibility_label(crate::i18n::ui_tr!("settings.title"))
        .w(px(154.))
        .flex_shrink_0()
        .p_3()
        .gap_1()
        .readable_surface()
        .border_r_1()
        .border_color(chrome::border);
    for (ix, label, icon) in [
        (
            0,
            crate::i18n::ui_tr!("settings.tab_appearance") as fn() -> SharedString,
            Icon::Settings,
        ),
        (
            1,
            crate::i18n::ui_tr!("settings.tab_preview") as fn() -> SharedString,
            Icon::File,
        ),
        (
            2,
            crate::i18n::ui_tr!("settings.tab_syntax") as fn() -> SharedString,
            Icon::Pencil,
        ),
    ] {
        navigation = navigation.child(
            nsh_base::tab()
                .selected(move || page.get() == ix)
                .accessibility_label(label)
                .test_id(&format!("settings-section-{ix}"))
                .h(px(32.))
                .justify_center()
                .px_2()
                .rounded(px(5.))
                .bg(move || {
                    if page.get() == ix {
                        chrome::selected_background()
                    } else {
                        chrome::inactive_tab_background()
                    }
                })
                .on_press(move |_: &()| page.set(ix))
                .child(
                    chrome::row()
                        .test_id(&format!("settings-section-content-{ix}"))
                        .child(icons::icon(icon))
                        .child(text(label).text_size(px(13.)).line_height(px(18.))),
                ),
        );
    }
    let hub = view()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .bg(chrome::background)
        .overflow_hidden()
        .child(
            chrome::row()
                .items_stretch()
                .gap(px(0.))
                .flex_1()
                .min_h_0()
                .child(navigation)
                .child(
                    scroll()
                        .test_id("settings-content")
                        .bg(chrome::background)
                        .flex_1()
                        .min_w_0()
                        .child(dynamic(move || settings_page().page(page.get()))),
                ),
        );
    view()
        .test_id("settings-hub")
        .flex_1()
        .min_h_0()
        .min_w_0()
        .bg(chrome::background)
        .text_color(chrome::foreground)
        .text_size(px(13.))
        .child(hub)
        .into_element()
}

#[derive(Clone, PartialEq, Props)]
struct SettingsPageProps {
    page: u32,
}

#[component]
fn SettingsPage(props: SettingsPageProps) -> impl IntoElement {
    let page = props.page;
    use nsh_core::element::desktop::MenuItem;
    let s = settings();
    let mut body = view().p(px(24.)).gap(px(4.));
    if page == 0 {
        body = body
            .child(
                text(crate::i18n::ui_tr!("settings.tab_appearance"))
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(setting_row()
                .title(crate::i18n::ui_tr!("settings.language"))
                .description(crate::i18n::ui_tr!("settings.language_hint"))
                .control(option_menu(
                    move || s.with(|s| SharedString::from(s.language.label())),
                    move || {
                        crate::i18n::Language::ALL
                            .into_iter()
                            .map(|lang| {
                                MenuItem::new(lang.label())
                                    .checked(s.with_untracked(|s| s.language == lang))
                                    .on_select(move || update_settings(|s| s.language = lang))
                            })
                            .collect()
                    },
                ),
            ))
            .child(setting_row()
                .title(crate::i18n::ui_tr!("settings.appearance"))
                .description(crate::i18n::ui_tr!("settings.appearance_desc"))
                .control(option_menu(
                    move || s.with(|s| appearance_label(s.appearance)),
                    move || {
                        Appearance::ALL
                            .into_iter()
                            .map(|mode| {
                                MenuItem::new(appearance_label(mode).to_string())
                                    .checked(s.with_untracked(|s| s.appearance == mode))
                                    .on_select(move || update_settings(|s| s.appearance = mode))
                            })
                            .collect()
                    },
                ),
            ))
            .child(setting_row()
                .title(crate::i18n::ui_tr!("settings.liquid_glass"))
                .description(crate::i18n::ui_tr!("settings.liquid_glass_desc"))
                .control(nsh_base::switch()
                    .test_id("settings-liquid-glass")
                    .accessibility_label(crate::i18n::ui_tr!("settings.liquid_glass"))
                    .checked(move || s.with(|s| s.liquid_glass))
                    .on_change(move |enabled: &bool| update_settings(|s| s.liquid_glass = *enabled))
                    .w(px(36.))
                    .h(px(20.))
                    .rounded_full()
                    .bg(move || {
                        if s.with(|s| s.liquid_glass) {
                            rgb(0x4c8bf5)
                        } else {
                            chrome::selected_background()
                        }
                    })
                    .track_class("relative w-[36px] h-[20px]")
                    .thumb_class("absolute top-[2px] left-[2px] size-4 rounded-full bg-white shadow-sm checked:translate-x-4 transition-transform"),
            ))
            .child(number_setting(
                "ui",
                crate::i18n::ui_tr!("settings.ui_font_size"),
                crate::i18n::ui_tr!("settings.ui_font_size_desc"),
            ));
    } else if page == 1 {
        body = body
            .child(
                text(crate::i18n::ui_tr!("settings.tab_preview"))
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                setting_row()
                    .title(crate::i18n::ui_tr!("settings.font"))
                    .description(crate::i18n::ui_tr!("settings.font_hint"))
                    .control(font_menu()),
            )
            .child(number_setting(
                "json",
                crate::i18n::ui_tr!("settings.font_size"),
                crate::i18n::ui_tr!("settings.font_size_desc"),
            ));
        for key in 0..4 {
            let (title, description): SettingLabels = match key {
                0 => (
                    crate::i18n::ui_tr!("settings.line_numbers"),
                    crate::i18n::ui_tr!("settings.line_numbers_desc"),
                ),
                1 => (
                    crate::i18n::ui_tr!("settings.wrap_raw_lines"),
                    crate::i18n::ui_tr!("settings.wrap_raw_lines_desc"),
                ),
                2 => (
                    crate::i18n::ui_tr!("settings.sort_object_keys"),
                    crate::i18n::ui_tr!("settings.sort_object_keys_desc"),
                ),
                _ => (
                    crate::i18n::ui_tr!("settings.expand_json_strings"),
                    crate::i18n::ui_tr!("settings.expand_json_strings_desc"),
                ),
            };
            body = body.child(
                setting_row().title(title).description(description).control(
                    chrome::checkbox(move || {
                        s.with(|s| match key {
                            0 => s.line_numbers,
                            1 => s.wrap_raw_lines,
                            2 => s.sort_object_keys,
                            _ => s.expand_json_strings,
                        })
                    })
                    .on_change(move |checked: &bool| {
                        update_settings(|s| match key {
                            0 => s.line_numbers = *checked,
                            1 => s.wrap_raw_lines = *checked,
                            2 => s.sort_object_keys = *checked,
                            _ => s.expand_json_strings = *checked,
                        })
                    }),
                ),
            );
        }
    } else {
        body = body.child(
            text(crate::i18n::ui_tr!("settings.tab_syntax"))
                .text_size(px(18.))
                .font_weight(FontWeight::SEMIBOLD),
        );
        for dark_mode in [true, false] {
            let (title, description): SettingLabels = if dark_mode {
                (
                    crate::i18n::ui_tr!("settings.syntax_dark"),
                    crate::i18n::ui_tr!("settings.syntax_dark_desc"),
                )
            } else {
                (
                    crate::i18n::ui_tr!("settings.syntax_light"),
                    crate::i18n::ui_tr!("settings.syntax_light_desc"),
                )
            };
            body = body.child(setting_row().title(title).description(description).control(
                option_menu(
                    move || {
                        s.with(|s| {
                            if dark_mode {
                                s.syntax_dark.clone()
                            } else {
                                s.syntax_light.clone()
                            }
                        })
                    },
                    move || {
                        crate::syntax::theme_names()
                            .into_iter()
                            .map(|name| {
                                MenuItem::new(name)
                                    .checked(s.with_untracked(|s| {
                                        if dark_mode {
                                            s.syntax_dark == name
                                        } else {
                                            s.syntax_light == name
                                        }
                                    }))
                                    .on_select(move || {
                                        update_settings(|s| {
                                            if dark_mode {
                                                s.syntax_dark = name.into()
                                            } else {
                                                s.syntax_light = name.into()
                                            }
                                        })
                                    })
                            })
                            .collect()
                    },
                ),
            ));
            body = body.child(preview(dark_mode));
        }
    }
    body.into_element()
}

#[cfg(test)]
mod component_tests {
    use super::*;
    use std::time::Duration;

    #[component]
    fn SettingRowHarness() -> impl IntoElement {
        let title = signal(SharedString::from("Before title"));
        let description = signal(SharedString::from("Before description"));
        let presses = signal(0u32);
        view()
            .child(
                setting_row().title(title).description(description).control(
                    nsh_base::button()
                        .test_id("slot-control")
                        .on_press(move || presses.update(|count| *count += 1))
                        .child(text("Control")),
                ),
            )
            .child(
                nsh_base::button()
                    .test_id("change-row")
                    .on_press(move || {
                        title.set("After title".into());
                        description.set("After description".into());
                    })
                    .child(text("Change")),
            )
            .child(text(move || format!("Control presses: {}", presses.get())))
    }

    #[test]
    fn setting_row_updates_labels_without_remounting_control_slot() {
        let mut app =
            nsh_testing::Headless::start(nsh_engine::EngineConfig::new(nsh_engine::Root::of::<
                SettingRowHarness,
            >()))
            .unwrap();
        app.wait_for_within("text:Before title", Duration::from_secs(3))
            .unwrap();
        let control = app.screen().id("id:slot-control").unwrap();
        app.press("id:change-row").unwrap();
        app.wait_for_within("text:After title", Duration::from_secs(3))
            .unwrap();
        app.wait_for_within("text:After description", Duration::from_secs(3))
            .unwrap();
        assert_eq!(control, app.screen().id("id:slot-control").unwrap());
        app.press("id:slot-control").unwrap();
        app.wait_for_within("text:Control presses: 1", Duration::from_secs(3))
            .unwrap();
    }
}

/// The code-font dropdown: the system's monospace font, then the installed
/// monospace fonts, searchable once the list is long.
fn font_menu() -> impl IntoElement {
    fonts::ensure_loaded();
    let s = settings();
    nsh_base::select()
        .test_id("settings-font")
        .accessibility_label(crate::i18n::ui_tr!("settings.font"))
        .items(fonts::items)
        .value(move || {
            nsh_base::SelectValue::Controlled(Some(
                s.with(|s| s.font_family.clone().unwrap_or_default()).into(),
            ))
        })
        .on_change(move |value: &Option<SharedString>| {
            update_settings(|s| {
                s.font_family = value
                    .as_ref()
                    .filter(|family| !family.is_empty())
                    .map(|family| family.to_string())
            })
        })
        .searchable(true)
        .search_placeholder(crate::i18n::ui_tr!("settings.font_search"))
        .search_test_id("settings-font-search")
        .search_class("m-1 h-[26px] px-2 text-[12px] rounded-[5px] border border-input bg-background")
        .popup_class("bg-popover text-popover-foreground rounded-md border border-border shadow-md min-w-[180px]")
        .list_class("max-h-[240px] p-1")
        .item_class("px-2 py-1 text-[12px] rounded-sm focus:bg-accent selected:bg-secondary")
        .trigger(
            chrome::row()
                .test_id("settings-font-trigger")
                .w_full()
                .h(px(26.))
                .px_2()
                .justify_between()
                .border_1()
                .rounded(px(5.))
                .border_color(chrome::border)
                .bg(chrome::background)
                .child(
                    text(move || {
                        s.with(|s| match &s.font_family {
                            Some(family) => SharedString::from(family.clone()),
                            None => crate::i18n::ui_tr!("settings.font_follow_system")(),
                        })
                    })
                    .text_size(px(12.)),
                )
                .child(icons::icon(Icon::ChevronDown).size(px(12.))),
        )
}

fn appearance_label(mode: Appearance) -> SharedString {
    match mode {
        Appearance::System => crate::tr!("settings.mode_system"),
        Appearance::Light => crate::tr!("settings.mode_light"),
        Appearance::Dark => crate::tr!("settings.mode_dark"),
    }
}

fn number_setting(
    kind: &'static str,
    title: fn() -> SharedString,
    description: fn() -> SharedString,
) -> impl IntoElement {
    let s = settings();
    let range = if kind == "ui" {
        Settings::UI_FONT_SIZE_RANGE
    } else {
        Settings::FONT_SIZE_RANGE
    };
    setting_row().title(title).description(description).control(
        nsh_base::number_input()
            .test_id(&format!("settings-{kind}-font-size"))
            .accessibility_label(title)
            .value(move || {
                Some(s.with(|s| {
                    if kind == "ui" {
                        s.ui_font_size
                    } else {
                        s.font_size
                    }
                }) as f64)
            })
            .min(range.0 as f64)
            .max(range.1 as f64)
            .step(1.)
            .h(px(28.))
            .flex_row()
            .items_center()
            .controls_right(true)
            .input_class("flex-1 min-w-0 h-full px-2 text-[12px]")
            .border_1()
            .border_color(chrome::border)
            .rounded(px(5.))
            .increment_button(icons::icon(Icon::ChevronUp).size(px(10.)))
            .decrement_button(icons::icon(Icon::ChevronDown).size(px(10.)))
            .increment_button_style(|s| s.w(px(20.)).h(px(13.)).items_center().justify_center())
            .decrement_button_style(|s| s.w(px(20.)).h(px(13.)).items_center().justify_center())
            .on_change(move |v: &Option<f64>| {
                if let Some(value) = v {
                    update_settings(|s| {
                        if kind == "ui" {
                            s.ui_font_size = Settings::clamp_ui_font_size(*value as f32)
                        } else {
                            s.font_size = Settings::clamp_font_size(*value as f32)
                        }
                    });
                }
            }),
    )
}

fn preview(dark_mode: bool) -> View {
    let mode = if dark_mode {
        crate::syntax::SyntaxMode::Dark
    } else {
        crate::syntax::SyntaxMode::Light
    };
    let mut card = view()
        .p_3()
        .gap_1()
        .rounded_md()
        .border_1()
        .border_color(chrome::border)
        .bg(if dark_mode {
            rgb(0x202124)
        } else {
            rgb(0xffffff)
        })
        .font_family("monospace")
        .text_size(px(12.));
    for (key, value, token) in [
        ("name", "\"HJson\"", 0),
        ("nodes", "48192", 1),
        ("active", "true", 2),
        ("parent", "null", 3),
    ] {
        card = card.child(
            chrome::row()
                .child(
                    text(key)
                        .w(px(60.))
                        .text_color(move || crate::syntax::colors_for(mode).key),
                )
                .child(text(value).text_color(move || {
                    let c = crate::syntax::colors_for(mode);
                    match token {
                        0 => c.string,
                        1 => c.number,
                        2 => c.bool_kw,
                        _ => c.null,
                    }
                })),
        );
    }
    card
}
