use super::*;
use nsh_base::{EditorChange, EditorDecoration, EditorGutterMark};

#[derive(Clone, PartialEq, Props)]
pub(super) struct ComparisonSideProps {
    pub tab_id: u64,
    pub side: usize,
}

#[component]
pub(super) fn ComparisonSide(props: ComparisonSideProps) -> impl IntoElement {
    let app = crate::app::context();
    let state = super::context();
    let id = props.tab_id;
    let side = props.side;
    assert!(side < 2, "a comparison has two sides");
    let displayed = signal(String::new());
    effect(move || {
        displayed.set(
            state
                .result
                .with(|r| {
                    r.as_ref().map(|r| {
                        if side == 0 {
                            r.pretty_a.clone()
                        } else {
                            r.pretty_b.clone()
                        }
                    })
                })
                .unwrap_or_else(|| state.text[side].get()),
        )
    });
    let header = chrome::strip()
        .child(text(move || {
            if side == 0 {
                crate::tr!("Side A")
            } else {
                crate::tr!("Side B")
            }
        }))
        .child(text(move || {
            state.sides.with(|s| {
                s[side].as_ref().map_or("Manual input".into(), |s| {
                    format!("{} · {}", s.kind.label(), s.title)
                })
            })
        }))
        .child(chrome::button(crate::i18n::ui_tr!("Open"), move || {
            source_menu::menu(
                app,
                Some(LoadSlot::Diff(id, side)),
                state
                    .sides
                    .with_untracked(|s| s[side].as_ref().and_then(|s| s.url.clone())),
            )
        }))
        .child(chrome::button(crate::i18n::ui_tr!("Edit"), move || {
            state.generation.update(|g| *g += 1);
            state.busy.set(false);
            state.result.set(None);
        }))
        .child(chrome::button(
            crate::i18n::ui_tr!("Copy all JSON"),
            move || {
                drop(set_clipboard_text(displayed.get_untracked()));
            },
        ));
    nsh_core::prelude::view()
        .flex_1()
        .min_h_0()
        .child(header)
        .child(
            json_text::editor(displayed, &state.editors[side])
                .bg(chrome::background)
                .test_id(if side == 0 {
                    "diff-editor-0"
                } else {
                    "diff-editor-1"
                })
                .highlighting(false)
                .read_only(move || state.result.get().is_some())
                .on_change(move |change: &EditorChange| {
                    if state.result.get_untracked().is_none() {
                        let v = change.value.to_string();
                        state.text[side].set(v.clone());
                        displayed.set(v);
                    }
                })
                .decorations(move || decorations(state, side, &displayed.get())),
        )
        .into_element()
}

fn decorations(state: DiffState, side: usize, text: &str) -> Vec<EditorDecoration> {
    let mut marks = json_text::syntax_decorations(text);
    state.result.with(|r| {
        if let Some(r) = r {
            for (ix, e) in r.entries.iter().enumerate() {
                if let Some(line) = if side == 0 { e.a_line } else { e.b_line } {
                    let color = match e.kind {
                        DiffKind::Added => "green",
                        DiffKind::Removed => "red",
                        DiffKind::Modified => "amber",
                        DiffKind::TypeChanged => "blue",
                    };
                    let mut d = EditorDecoration::default();
                    d.range = json_text::line_range(text, line);
                    d.line_class = Some(
                        format!(
                            "bg-{color}-500/{}",
                            if state.current.get() == Some(ix) {
                                25
                            } else {
                                10
                            }
                        )
                        .into(),
                    );
                    let mut g = EditorGutterMark::default();
                    g.class = Some(format!("bg-{color}-500").into());
                    d.gutter = Some(g);
                    marks.push(d);
                }
            }
        }
    });
    marks
}

#[component]
pub(super) fn ChangeList() -> impl IntoElement {
    let state = super::context();
    list(
        move || {
            state
                .result
                .with(|r| r.as_ref().map_or(0, |r| r.entries.len()))
        },
        move |pos| {
            nsh_core::prelude::view()
                .py_1()
                .px_3()
                .on_press(move || state.select(pos.index()))
                .bg(move || {
                    if state.current.get() == Some(pos.index()) {
                        nsh_base::theme().secondary
                    } else {
                        nsh_base::theme().background
                    }
                })
                .child(text(move || {
                    state.result.with(|r| {
                        r.as_ref().and_then(|r| r.entries.get(pos.index())).map_or(
                            String::new(),
                            |e| {
                                format!(
                                    "{} {} · {} · {} → {}",
                                    e.kind.glyph(),
                                    e.kind.label(),
                                    e.path,
                                    e.old,
                                    e.new
                                )
                            },
                        )
                    })
                }))
        },
    )
    .h(px(190.))
    .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_text_and_marks_follow_semantic_anchors() {
        let a = serde_json::json!({"名字":"旧","gone":1});
        let b = serde_json::json!({"名字":"新","added":2});
        let out = algo::diff_values(&a, &b);
        assert_eq!(out.entries.len(), 3);
        for entry in out.entries {
            if let Some(line) = entry.a_line {
                assert!(!out.pretty_a.lines().nth(line).unwrap().is_empty());
            }
            if let Some(line) = entry.b_line {
                assert!(!out.pretty_b.lines().nth(line).unwrap().is_empty());
            }
        }
    }
}
