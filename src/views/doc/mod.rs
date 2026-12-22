//! Document state and NSH view. The JSON model and row filtering are unchanged.
use crate::components::chrome::ChromeSurface;
use crate::{
    app::{HJsonApp, LoadSlot},
    components::{chrome, json_text, source_menu},
    document::{LoadedDocument, SourceKind},
    error::off_thread,
    json_model::JsonTree,
};

use nsh_base::{Editor, EditorApi};

use nsh_core::prelude::*;
use std::{collections::HashSet, sync::Arc, time::Duration};

mod raw_panel;
mod tree_panel;

#[derive(Clone, Copy)]
pub(crate) struct DocState {
    pub owner: Owner,
    pub doc: Signal<Arc<JsonTree>>,
    pub raw: Signal<String>,
    pub editable: Signal<bool>,
    pub raw_focused: Signal<bool>,
    pub expanded: Signal<HashSet<usize>>,
    pub selected: Signal<Option<usize>>,
    pub query: Signal<String>,
    pub pane: Signal<u8>,
    pub editor: ComponentRef<Editor>,
    pub search_ref: ElementRef,
    pub tree_ref: ComponentRef<nsh_base::Tree>,
    pub tree_focus_ref: ElementRef,
    pub generation: Signal<u64>,
    pub error: Signal<String>,
    pub kind: SourceKind,
    pub url: Signal<Option<String>>,
}

impl DocState {
    pub(crate) fn new(loaded: LoadedDocument) -> Self {
        let doc = loaded.parsed.with_string_expansion(
            crate::views::settings::settings().with_untracked(|s| s.expand_json_strings),
        );
        Self {
            owner: Owner::current(),
            raw: signal(doc.pretty.clone()),
            doc: signal_with(doc, SignalEquals::Never),
            editable: signal(false),
            raw_focused: signal(false),
            expanded: signal(HashSet::from([0])),
            selected: signal(None),
            query: signal(String::new()),
            pane: signal(0),
            editor: component_ref(),
            search_ref: element_ref(),
            tree_ref: component_ref(),
            tree_focus_ref: element_ref(),
            generation: signal(0),
            error: signal(String::new()),
            kind: loaded.kind,
            url: signal(loaded.url),
        }
    }

    pub(crate) fn expand_all(self) {
        self.expanded.set(self.doc.with_untracked(|doc| {
            doc.nodes
                .iter()
                .enumerate()
                .filter_map(|(id, n)| (!n.children.is_empty()).then_some(id))
                .collect()
        }));
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.run(nsh_base::EditorCommand::UnfoldAll);
        }
    }

    pub(crate) fn collapse_all(self) {
        self.expanded.set(HashSet::from([0]));
        if let Some(api) = self.editor.api::<EditorApi>() {
            api.run(nsh_base::EditorCommand::FoldAll);
        }
    }

    pub(crate) fn select(self, id: usize) {
        self.selected.set(Some(id));
        if let Some(line) = self
            .doc
            .with_untracked(|doc| doc.nodes.get(id).and_then(|n| n.line))
            && let Some(api) = self.editor.api::<EditorApi>()
        {
            api.go_to_line(line as u32);
        }
    }

    fn sync(self, text: String) {
        if !self.editable.get_untracked() {
            return;
        }
        let mut ticket = 0;
        self.generation.update(|g| {
            *g += 1;
            ticket = *g;
        });
        self.owner.run(|| {
            spawn(async move {
                timer(Duration::from_millis(180)).await;
                if self.generation.get_untracked() != ticket {
                    return;
                }
                let result = match off_thread(move || JsonTree::parse_literal(&text)).await {
                    Ok(result) => result.map_err(|error| error.to_string()),
                    Err(error) => Err(error.message()),
                };
                if self.generation.get_untracked() != ticket || !self.editable.get_untracked() {
                    return;
                }
                match result {
                    Ok(doc) => {
                        self.doc.set(Arc::new(doc));
                        self.error.set(String::new());
                    }
                    Err(error) => self.error.set(error.to_string()),
                }
            })
        });
    }

    fn lock(self) {
        self.generation.update(|g| *g += 1);
        if self.editable.get_untracked() {
            match JsonTree::parse_with_options(
                &self.raw.get_untracked(),
                crate::views::settings::settings().with_untracked(|s| s.expand_json_strings),
            ) {
                Ok(doc) => {
                    self.raw.set(doc.pretty.clone());
                    self.doc.set(Arc::new(doc));
                    self.editable.set(false);
                    self.error.set(String::new());
                }
                Err(error) => self.error.set(error.to_string()),
            }
        } else {
            self.editable.set(true);
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub(crate) struct DocumentPageProps {
    pub tab_id: u64,
}

pub(super) fn context() -> DocState {
    use_context().expect("DocState context must be provided by the document tab")
}

/// A mounted document view; its model and editor refs stay with the tab.
#[component]
pub(crate) fn DocumentPage(props: DocumentPageProps) -> impl IntoElement {
    let state = context();
    let id = props.tab_id;
    effect(move || {
        let enabled = crate::views::settings::settings().with(|s| s.expand_json_strings);
        if !state.editable.get_untracked() {
            let doc = state.doc.get_untracked().with_string_expansion(enabled);
            state.raw.set(doc.pretty.clone());
            state.doc.set(doc);
        }
    });
    effect(move || {
        if state.raw_focused.get() && !state.editable.get() && state.pane.get() == 0 {
            on_key_with(
                "tab",
                KeyOptions {
                    for_focus: true,
                    when: nsh_core::keymap::When::Always,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| {
                    state.owner.run(|| {
                        spawn(async move {
                            next_frame().await;
                            if let Some(api) = state.tree_ref.api::<nsh_base::TreeApi>() {
                                api.focus();
                            }
                            state.raw_focused.set(false);
                        })
                    });
                },
            );
        }
    });
    let raw = raw_panel::raw_panel().tab_id(id);
    let tree = tree_panel::tree_panel();
    let split = nsh_base::h_resizable()
        .handle_accessibility_label("Raw / Tree")
        .handle_class("h-full bg-[#d0d0d0] dark:bg-[#50545a] group-hover:bg-[#4c8bf5] group-active:bg-[#4c8bf5]")
        .child(
            nsh_base::resizable_panel()
                .visible(move || state.pane.get() != 2)
                .child(raw),
        )
        .child(
            nsh_base::resizable_panel()
                .visible(move || state.pane.get() != 1)
                .child(tree),
        );
    let mut footer = chrome::row().test_id("doc-status").h(px(28.)).px(px(12.)).flex_shrink_0()
        .border_t_1().border_color(chrome::border).chrome_surface()
        .child(nsh_icon::icon(move || crate::components::icons::json_type(state.doc.with(|doc| state.selected.get().and_then(|id| doc.nodes.get(id)).map_or(crate::json_model::JsonType::Object, |n| n.typ))))
            .size(px(14.)).text_color(move || type_color(state.doc.with(|doc| state.selected.get().and_then(|id| doc.nodes.get(id)).map_or(crate::json_model::JsonType::Object, |n| n.typ)))))
        .child(text(move || state.doc.with(|doc| state.selected.get().and_then(|id| doc.nodes.get(id)).map_or(String::new(), |n| n.typ.label().to_string())))
            .text_size(px(12.)).text_color(chrome::foreground))
        .child(chrome::stat(move || {
            if !state.error.get().is_empty() { return state.error.get(); }
            state.doc.with(|doc| state.selected.get().map_or_else(|| crate::tr!("Select a node to see its JSONPath and locate it in the raw text — ↑↓ nodes, Tab panes, ⌘F filter").to_string(), |id| doc.json_path(id)))
        }).font_family("monospace").flex_1().min_w_0());
    use crate::components::icons::Icon;
    let mut modes = nsh_base::toggle_group()
        .axis(nsh_core::geometry::Axis::Horizontal)
        .test_id("pane-modes")
        .flex_row()
        .items_center()
        .gap(px(6.));
    for (icon, label, pane) in [
        (
            Icon::Split,
            crate::i18n::ui_tr!("Split") as fn() -> SharedString,
            0,
        ),
        (
            Icon::Text,
            crate::i18n::ui_tr!("Text") as fn() -> SharedString,
            1,
        ),
        (
            Icon::Tree,
            crate::i18n::ui_tr!("Tree") as fn() -> SharedString,
            2,
        ),
    ] {
        modes = modes.child(
            chrome::icon_toggle(
                icon,
                label,
                move || state.pane.get() == pane,
                move || state.pane.set(pane),
            )
            .test_id(&format!("pane-mode-{pane}")),
        );
    }
    footer = footer.child(modes);
    nsh_core::prelude::view()
        .flex_1()
        .min_h_0()
        .child(split.flex_1().min_h_0())
        .child(footer)
        .into_element()
}

pub(crate) fn type_color(typ: crate::json_model::JsonType) -> Rgba {
    use crate::json_model::JsonType::*;
    match (dark(), typ) {
        (true, Object | Number) => rgb(0x79c0ff),
        (true, Array) => rgb(0xffa657),
        (true, String) => rgb(0x7ee787),
        (true, Bool) => rgb(0xd2a8ff),
        (true, Null) => chrome::muted(),
        (false, Object | Number) => rgb(0x0057bc),
        (false, Array) => rgb(0xa33b00),
        (false, String) => rgb(0x116329),
        (false, Bool) => rgb(0x8250df),
        (false, Null) => chrome::muted(),
    }
}
