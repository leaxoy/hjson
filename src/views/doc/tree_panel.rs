use super::*;
use crate::components::json_tree::build_tree_items;
use nsh_base::{TreeEntry, TreeItem};

use nsh_core::element::desktop::{MenuItem, popup_menu};

#[component]
pub(super) fn TreePanel() -> impl IntoElement {
    let app = crate::app::context();
    let state = super::context();
    let settings = crate::views::settings::settings();
    let model = computed(move || {
        state.doc.with(|doc| {
            build_tree_items(
                doc,
                (!state.query.get().is_empty())
                    .then(|| state.query.get().to_lowercase())
                    .as_deref(),
                settings.with(|s| s.sort_object_keys),
            )
        })
    });
    let focused = signal(false);
    state.tree_focus_ref.on_focus_in(move || focused.set(true));
    state
        .tree_focus_ref
        .on_focus_out(move || focused.set(false));
    // Tree owns its arrows, selection and scrolling. Only cross-pane Tab is ours.
    effect(move || {
        if focused.get() && state.pane.get() == 0 {
            for key in ["tab", "shift+tab"] {
                on_key_with(
                    key,
                    KeyOptions {
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        state.owner.run(|| {
                            spawn(async move {
                                next_frame().await;
                                if let Some(api) = state.editor.api::<EditorApi>() {
                                    api.focus();
                                    state.raw_focused.set(true);
                                }
                            })
                        });
                    },
                );
            }
        }
    });
    let header = chrome::strip()
        .test_id("tree-toolbar")
        .child(text(crate::i18n::ui_tr!("Tree")).font_weight(FontWeight::SEMIBOLD))
        .child(chrome::stat(move || {
            if state.query.get().is_empty() {
                format!("{} nodes", state.doc.with(|d| d.nodes.len()))
            } else {
                format!("Filtered · {} matches", model.with(|m| m.1))
            }
        }))
        .child(chrome::spacer())
        .child(
            chrome::field(
                state.query,
                crate::tr!("Search keys or values… (filters the tree)"),
            )
            .element_ref(&state.search_ref)
            .test_id("tree-search")
            .w(px(220.))
            .min_w(px(100.)),
        )
        .child(
            chrome::icon_button(
                crate::components::icons::Icon::Expand,
                crate::i18n::ui_tr!("Expand all"),
                || false,
                move || state.expand_all(),
            )
            .test_id("tree-expand"),
        )
        .child(
            chrome::icon_button(
                crate::components::icons::Icon::Collapse,
                crate::i18n::ui_tr!("Collapse all"),
                || false,
                move || state.collapse_all(),
            )
            .test_id("tree-collapse"),
        );
    let tree = nsh_base::tree()
        .component_ref(&state.tree_ref)
        .items(move || model.with(|m| m.0.clone()))
        .expanded(move || {
            if state.query.get().is_empty() {
                let mut ids: Vec<usize> = state.expanded.with(|ids| ids.iter().copied().collect());
                ids.sort_unstable();
                Some(
                    ids.into_iter()
                        .map(|id| SharedString::from(id.to_string()))
                        .collect::<Vec<_>>(),
                )
            } else {
                // Filtering reveals matching ancestors without mutating saved expansion.
                Some(model.with(|m| expanded_items(&m.0)))
            }
        })
        .selected(move || {
            state
                .selected
                .get()
                .map(|id| SharedString::from(id.to_string()))
        })
        .on_expanded_change(move |ids: &Vec<SharedString>| {
            if state.query.get_untracked().is_empty() {
                state
                    .expanded
                    .set(ids.iter().filter_map(|id| id.parse().ok()).collect());
            }
        })
        .on_selected_change(move |id: &SharedString| {
            if let Ok(id) = id.parse() {
                state.select(id);
            }
        })
        .on_context_menu(move |_: &ContextMenuEvent| {
            if let Some(id) = state.selected.get_untracked() {
                node_menu(app, state, id);
            }
        })
        .accessibility_label(crate::i18n::ui_tr!("Tree"))
        .item_class("group")
        .render_item(move |entry: &TreeEntry| render_node(app, state, entry))
        .flex_1()
        .min_h_0();
    nsh_core::prelude::view()
        .test_id("tree-pane")
        .flex_1()
        .min_w_0()
        .min_h_0()
        .app_class(move || {
            if state.pane.get() == 1 {
                Some(SharedString::from("hidden"))
            } else {
                None
            }
        })
        .child(header)
        .child(
            nsh_core::prelude::view()
                .element_ref(&state.tree_focus_ref)
                .test_id("json-tree")
                .bg(chrome::background)
                .flex_1()
                .min_h_0()
                .child(tree),
        )
        .into_element()
}

fn expanded_items(items: &[TreeItem]) -> Vec<SharedString> {
    let mut ids = Vec::new();
    let mut stack: Vec<_> = items.iter().collect();
    while let Some(item) = stack.pop() {
        if item.expandable || !item.children.is_empty() {
            ids.push(item.id.clone());
            stack.extend(&item.children);
        }
    }
    ids
}

fn render_node(app: HJsonApp, state: DocState, entry: &TreeEntry) -> AnyElement {
    let id = entry.id.parse::<usize>().expect("JSON node id");
    let depth = entry.depth;
    let folder = entry.folder;
    let settings = crate::views::settings::settings();
    let typ = move || {
        state.doc.with(|d| {
            d.nodes
                .get(id)
                .map_or(crate::json_model::JsonType::Null, |n| n.typ)
        })
    };
    nsh_core::prelude::view()
        .test_id(&format!("tree-node-{id}"))
        .flex_row()
        .items_center()
        .gap(px(6.))
        .pr(px(12.))
        .pl(px(8. + depth as f32 * 16.))
        .h(move || px(settings.with(|s| s.row_height() + 6.)))
        .bg(move || {
            if state.selected.get() == Some(id) {
                chrome::hover_background()
            } else {
                chrome::background()
            }
        })
        .app_class("hover:bg-secondary")
        .font_family(move || settings.with(|s| s.mono_family()))
        .text_size(move || px(settings.with(|s| s.json_font())))
        .on_context_menu(move |_: &ContextMenuEvent| node_menu(app, state, id))
        .child(
            nsh_icon::icon(nsh_icon_lucide::Lucide::ChevronRight)
                .size(px(10.))
                .app_class("group-aria-expanded:rotate-90")
                .style_when(move || !folder, |s| s.opacity(0.))
                .text_color(chrome::muted),
        )
        .child(
            nsh_icon::icon(move || crate::components::icons::json_type(typ()))
                .size(px(16.))
                .text_color(move || type_color(typ())),
        )
        .child(
            text(move || {
                state.doc.with(|d| {
                    d.nodes.get(id).map_or(String::new(), |n| {
                        if n.parent.is_none() {
                            String::new()
                        } else {
                            n.key
                                .clone()
                                .or_else(|| n.index.map(|i| format!("[{i}]")))
                                .unwrap_or_default()
                        }
                    })
                })
            })
            .font_weight(FontWeight::MEDIUM)
            .text_color(chrome::foreground)
            .truncate()
            .min_w_0(),
        )
        .child(
            text(move || {
                state.doc.with(|d| {
                    d.nodes
                        .get(id)
                        .map_or("", |n| if n.parent.is_some() { ":" } else { "" })
                })
            })
            .text_color(chrome::muted),
        )
        .child(
            text(move || {
                state
                    .doc
                    .with(|d| d.nodes.get(id).map_or(String::new(), |n| n.summary.clone()))
            })
            .text_color(move || type_color(typ()))
            .truncate()
            .min_w_0(),
        )
        .child(chrome::spacer())
        .child(
            text(move || {
                state.doc.with(|d| {
                    d.nodes.get(id).map_or(String::new(), |n| match n.typ {
                        crate::json_model::JsonType::Object => format!(
                            "· {} {}",
                            n.children.len(),
                            if n.children.len() == 1 { "key" } else { "keys" }
                        ),
                        crate::json_model::JsonType::Array => format!(
                            "· {} {}",
                            n.children.len(),
                            if n.children.len() == 1 {
                                "item"
                            } else {
                                "items"
                            }
                        ),
                        _ => String::new(),
                    })
                })
            })
            .text_color(chrome::muted)
            .flex_shrink_0(),
        )
        .child(
            text(move || {
                state
                    .doc
                    .with(|d| crate::json_model::hints::timestamp_hint(d, id).unwrap_or_default())
            })
            .text_color(chrome::muted)
            .text_size(px(11.))
            .truncate(),
        )
        .into_element()
}

fn node_menu(app: HJsonApp, state: DocState, id: usize) {
    let doc = state.doc.get_untracked();
    let mut items = vec![];
    for (label, value) in [
        (
            crate::tr!("Copy key").to_string(),
            doc.nodes[id].key.clone().unwrap_or_default(),
        ),
        (
            crate::tr!("Copy value").to_string(),
            doc.subtree_json_compact(id).unwrap_or_default(),
        ),
        (
            crate::tr!("Copy subtree (formatted)").to_string(),
            doc.subtree_json(id).unwrap_or_default(),
        ),
        (
            crate::tr!("Copy subtree (compact)").to_string(),
            doc.subtree_json_compact(id).unwrap_or_default(),
        ),
        (
            crate::tr!("Copy all JSON").to_string(),
            state.raw.get_untracked(),
        ),
        ("JSONPath".into(), doc.json_path(id)),
        ("JSON Pointer".into(), doc.json_pointer(id)),
        ("jq".into(), doc.jq_path(id)),
    ] {
        items.push(MenuItem::new(label).on_select(move || {
            drop(set_clipboard_text(value.clone()));
        }));
    }
    let text = doc.subtree_json(id).unwrap_or_default();
    let title = doc.json_path(id);
    items.push(
        MenuItem::new(crate::tr!("Open node in new tab").to_string()).on_select(move || {
            if let Ok(doc) =
                crate::document::from_text(SourceKind::Manual, title.clone(), text.clone(), None)
            {
                app.loaded(doc, None);
            }
        }),
    );
    if let Some(value) = doc.resolve_ref(id).and_then(|v| v.as_str()) {
        let copy = value.to_string();
        items.push(
            MenuItem::new(crate::tr!("Copy string without quotes").to_string()).on_select(
                move || {
                    drop(set_clipboard_text(copy.clone()));
                },
            ),
        );
        let value = value.to_string();
        items.push(
            MenuItem::new(crate::tr!("Parse string and open in new tab").to_string()).on_select(
                move || match crate::document::from_manual(
                    value.clone(),
                    crate::document::SourceKind::Manual
                        .default_title()
                        .to_string(),
                ) {
                    Ok(doc) => app.loaded(doc, None),
                    Err(error) => app.error(error.message()),
                },
            ),
        );
    }
    drop(popup_menu(items));
}
