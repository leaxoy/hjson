use super::*;
use crate::components::icons::Icon;
use nsh_base::EditorChange;

#[derive(Clone, PartialEq, Props)]
pub(super) struct RawPanelProps {
    pub tab_id: u64,
}

#[component]
pub(super) fn RawPanel(props: RawPanelProps) -> impl IntoElement {
    let app = crate::app::context();
    let state = super::context();
    let id = props.tab_id;
    let settings = crate::views::settings::settings();
    let header = chrome::strip()
        .test_id("raw-toolbar")
        .child(text(crate::i18n::ui_tr!("Raw")).font_weight(FontWeight::SEMIBOLD))
        .child(chrome::stat(move || {
            format!("{} lines", state.raw.with(|s| s.lines().count()))
        }))
        .child(chrome::stat(move || {
            crate::app::history::human_size(state.raw.with(|s| s.len()))
        }))
        .child(when(
            move || state.doc.with(|d| d.decoded_strings > 0),
            move || {
                chrome::stat(move || {
                    format!(
                        "{} JSON strings decoded",
                        state.doc.with(|d| d.decoded_strings)
                    )
                })
            },
        ))
        .child(chrome::spacer())
        .child(
            chrome::icon_button(
                Icon::File,
                crate::i18n::ui_tr!("Reload"),
                || false,
                move || {
                    source_menu::menu(app, Some(LoadSlot::Replace(id)), state.url.get_untracked())
                },
            )
            .test_id("doc-reload"),
        )
        .child(
            chrome::icon_toggle(
                Icon::Pencil,
                crate::i18n::ui_tr!("Edit / Lock"),
                move || state.editable.get(),
                move || state.lock(),
            )
            .test_id("doc-edit"),
        )
        .child(
            chrome::icon_toggle(
                Icon::Lines,
                crate::i18n::ui_tr!("Show line numbers"),
                move || settings.with(|s| s.line_numbers),
                || crate::views::settings::update_settings(|s| s.line_numbers = !s.line_numbers),
            )
            .test_id("doc-line-numbers"),
        )
        .child(chrome::icon_button(
            Icon::Expand,
            crate::i18n::ui_tr!("Expand all"),
            || false,
            move || state.expand_all(),
        ))
        .child(chrome::icon_button(
            Icon::Collapse,
            crate::i18n::ui_tr!("Collapse all"),
            || false,
            move || state.collapse_all(),
        ))
        .child(
            chrome::icon_button(
                Icon::Compare,
                crate::i18n::ui_tr!("Compare"),
                || false,
                move || {
                    let doc = state.doc.get_untracked();
                    app.new_diff(Some(LoadedDocument {
                        kind: state.kind,
                        title: app
                            .current()
                            .map_or("JSON".into(), |t| t.title.get_untracked()),
                        text: doc.source_text.clone(),
                        url: state.url.get_untracked(),
                        parsed: doc,
                    }));
                },
            )
            .test_id("doc-compare"),
        )
        .child(
            chrome::icon_button(
                Icon::Copy,
                crate::i18n::ui_tr!("Copy all JSON"),
                || false,
                move || {
                    drop(set_clipboard_text(state.raw.get_untracked()));
                },
            )
            .test_id("doc-copy"),
        )
        .child(
            chrome::icon_button(
                Icon::Download,
                crate::i18n::ui_tr!("Export"),
                || false,
                move || {
                    use nsh_core::element::desktop::{MenuItem, popup_menu};
                    drop(popup_menu(vec![
                        MenuItem::new(crate::tr!("Save formatted JSON").to_string()).on_select(
                            move || {
                                source_menu::export(
                                    app,
                                    state.raw.get_untracked(),
                                    "document.json".into(),
                                )
                            },
                        ),
                        MenuItem::new(crate::tr!("Save compact JSON").to_string()).on_select(
                            move || match serde_json::from_str::<serde_json::Value>(
                                &state.raw.get_untracked(),
                            )
                            .and_then(|v| serde_json::to_string(&v))
                            {
                                Ok(text) => source_menu::export(app, text, "document.json".into()),
                                Err(error) => app.error(error),
                            },
                        ),
                    ]));
                },
            )
            .test_id("doc-export"),
        );
    nsh_core::prelude::view()
        .test_id("raw-pane")
        .flex_1()
        .min_w_0()
        .min_h_0()
        .child(header)
        .child(
            json_text::editor(state.raw, &state.editor)
                .bg(chrome::background)
                .test_id("doc-editor")
                .read_only(move || !state.editable.get())
                .highlighting(false)
                .on_focus(move || state.raw_focused.set(true))
                .on_blur(move || state.raw_focused.set(false))
                .decorations(move || json_text::syntax_decorations(&state.raw.get()))
                .on_change(move |change: &EditorChange| {
                    let text = &change.value;
                    state.raw.set(text.to_string());
                    state.sync(text.to_string());
                }),
        )
        .into_element()
}
