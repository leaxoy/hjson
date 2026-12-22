//! Semantic JSON comparison rendered with two NSH editors, not a text diff.
use crate::{
    app::{HJsonApp, LoadSlot},
    components::{chrome, json_text, source_menu},
    document::{LoadedDocument, SourceKind},
    error::off_thread,
    json_model::JsonTree,
};

use nsh_base::{Editor, EditorApi};

use nsh_core::prelude::*;
use std::{collections::BTreeSet, sync::Arc};

mod algo;
mod config;
mod exemptions;
mod result;

use algo::{DiffKind, DiffOutput};

#[derive(Clone)]
pub(crate) struct SideSource {
    pub kind: SourceKind,
    pub title: String,
    pub url: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) struct DiffState {
    pub owner: Owner,
    pub sides: Signal<[Option<SideSource>; 2]>,
    pub text: [Signal<String>; 2],
    pub result: Signal<Option<Arc<DiffOutput>>>,
    pub ignored: Signal<BTreeSet<String>>,
    pub current: Signal<Option<usize>>,
    pub error: Signal<String>,
    pub generation: Signal<u64>,
    pub editors: [ComponentRef<Editor>; 2],
    pub busy: Signal<bool>,
}

impl DiffState {
    pub(crate) fn new() -> Self {
        Self {
            owner: Owner::current(),
            sides: signal_with([None, None], SignalEquals::Never),
            text: [signal(String::new()), signal(String::new())],
            result: signal_with(None, SignalEquals::Never),
            ignored: signal(BTreeSet::new()),
            current: signal(None),
            error: signal(String::new()),
            generation: signal(0),
            editors: [component_ref(), component_ref()],
            busy: signal(false),
        }
    }

    pub(crate) fn set_side(self, side: usize, doc: LoadedDocument) {
        if side > 1 {
            return;
        }
        self.generation.update(|g| *g += 1);
        self.busy.set(false);
        self.text[side].set(doc.text.clone());
        self.sides.update(|s| {
            s[side] = Some(SideSource {
                kind: doc.kind,
                title: doc.title,
                url: doc.url,
            })
        });
        self.result.set(None);
        self.error.set(String::new());
    }

    pub(crate) fn compare(self) {
        let texts = self.text.map(|s| s.get_untracked());
        let ignored = self.ignored.get_untracked();
        let expand = crate::views::settings::settings().with_untracked(|s| s.expand_json_strings);
        let mut ticket = 0;
        self.generation.update(|n| {
            *n += 1;
            ticket = *n;
        });
        self.busy.set(true);
        self.owner.run(|| {
            spawn(async move {
                let result = off_thread(move || -> Result<DiffOutput, String> {
                    let a = JsonTree::parse_with_options(&texts[0], expand)
                        .map_err(|e| format!("A: {e}"))?;
                    let b = JsonTree::parse_with_options(&texts[1], expand)
                        .map_err(|e| format!("B: {e}"))?;
                    Ok(algo::diff_values_with_ignored(&a.root, &b.root, &ignored))
                })
                .await
                .unwrap_or_else(|error| Err(error.message()));
                if self.generation.get_untracked() != ticket {
                    return;
                }
                self.busy.set(false);
                match result {
                    Ok(out) => {
                        self.current.set((!out.entries.is_empty()).then_some(0));
                        self.result.set(Some(Arc::new(out)));
                        self.error.set(String::new());
                    }
                    Err(error) => self.error.set(error),
                }
            })
        });
    }

    pub(crate) fn jump(self, delta: isize) {
        if let Some(result) = self.result.get_untracked() {
            let count = result.entries.len();
            if count == 0 {
                return;
            }
            let ix = (self.current.get_untracked().unwrap_or(0) as isize + delta)
                .rem_euclid(count as isize) as usize;
            self.select(ix);
        }
    }

    pub(crate) fn select(self, ix: usize) {
        self.current.set(Some(ix));
        if let Some(result) = self.result.get_untracked()
            && let Some(entry) = result.entries.get(ix)
        {
            for (side, line) in [entry.a_line, entry.b_line].into_iter().enumerate() {
                if let Some(line) = line
                    && let Some(api) = self.editors[side].api::<EditorApi>()
                {
                    api.go_to_line(line as u32);
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub(crate) struct ComparisonPageProps {
    pub tab_id: u64,
}

pub(super) fn context() -> DiffState {
    use_context().expect("DiffState context must be provided by the comparison tab")
}

#[component]
pub(crate) fn ComparisonPage(props: ComparisonPageProps) -> impl IntoElement {
    let app = crate::app::context();
    let state = context();
    let id = props.tab_id;
    effect(move || {
        let _ = crate::views::settings::settings().with(|s| s.expand_json_strings);
        if state.result.get_untracked().is_some() {
            state.compare();
        }
    });
    let header = chrome::strip()
        .child(chrome::button(crate::i18n::ui_tr!("Compare"), move || {
            state.compare()
        }))
        .child(chrome::button(
            crate::tr!("Swap sides (A ⇆ B)"),
            move || {
                state.sides.update(|s| s.swap(0, 1));
                let a = state.text[0].get_untracked();
                state.text[0].set(state.text[1].get_untracked());
                state.text[1].set(a);
                state.compare();
            },
        ))
        .child(chrome::button(
            crate::i18n::ui_tr!("Ignore fields…"),
            move || config::field_picker(app, state),
        ))
        .child(chrome::button(
            crate::tr!("Clear field exemptions"),
            move || {
                state.ignored.set(BTreeSet::new());
                state.compare();
            },
        ))
        .child(chrome::icon_button(
            crate::components::icons::Icon::ChevronUp,
            crate::i18n::ui_tr!("Previous change"),
            || false,
            move || state.jump(-1),
        ))
        .child(chrome::icon_button(
            crate::components::icons::Icon::ChevronDown,
            crate::i18n::ui_tr!("Next change"),
            || false,
            move || state.jump(1),
        ));
    let columns = nsh_base::h_resizable()
        .child(nsh_base::resizable_panel().child(result::comparison_side().tab_id(id).side(0usize)))
        .child(nsh_base::resizable_panel().child(result::comparison_side().tab_id(id).side(1usize)))
        .flex_1()
        .min_h_0();
    nsh_core::prelude::view()
        .flex_1()
        .min_h_0()
        .child(header)
        .child(columns)
        .child(when(
            move || state.result.get().is_some(),
            result::change_list,
        ))
        .child(chrome::status(move || {
            SharedString::from(if state.busy.get() {
                "Comparing…".into()
            } else if !state.error.get().is_empty() {
                state.error.get()
            } else {
                state.result.with(|r| {
                    r.as_ref().map_or(String::new(), |r| {
                        format!(
                            "{} changes · {} ignored fields",
                            r.entries.len(),
                            state.ignored.with(|s| s.len())
                        )
                    })
                })
            })
        }))
        .into_element()
}
