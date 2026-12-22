use super::*;

pub(super) fn field_picker(app: HJsonApp, state: DiffState) {
    let id = app.id();
    let _ = nsh_core::element::desktop::open_window(
        nsh_core::element::desktop::window()
            .id(format!("fields-{id}"))
            .title(crate::tr!("Field exemptions").to_string())
            .default_size(size(px(520.), px(560.)))
            .content(move || {
                let mut fields = state.ignored.try_get().unwrap_or_default();
                for text in state.text.map(|s| s.try_get().unwrap_or_default()) {
                    if let Ok(value) = serde_json::from_str(&text) {
                        exemptions::collect_field_names(&value, &mut fields);
                    }
                }
                let window = nsh_core::element::desktop::current_window();
                field_picker_panel()
                    .fields(
                        fields
                            .into_iter()
                            .map(SharedString::from)
                            .collect::<Vec<_>>(),
                    )
                    .initial_selected(
                        state
                            .ignored
                            .try_get()
                            .unwrap_or_default()
                            .into_iter()
                            .map(SharedString::from)
                            .collect::<Vec<_>>(),
                    )
                    .on_apply(move |fields: &Vec<SharedString>| {
                        if state.ignored.try_get().is_some() {
                            state
                                .ignored
                                .set(fields.iter().map(ToString::to_string).collect());
                            state.compare();
                        }
                        window.close();
                    })
            }),
    );
}

#[derive(Clone, PartialEq, Props)]
struct FieldPickerPanelProps {
    fields: Prop<Vec<SharedString>>,
    initial_selected: Vec<SharedString>,
}

#[derive(Event)]
enum FieldPickerPanelEvent {
    Apply(Vec<SharedString>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[component]
    fn PickerHarness() -> impl IntoElement {
        let fields = signal(vec![
            SharedString::from("noise"),
            SharedString::from("keep"),
        ]);
        let applied = signal(String::new());
        view()
            .flex_1()
            .min_h_0()
            .child(
                field_picker_panel()
                    .fields(fields)
                    .initial_selected(vec![SharedString::from("keep")])
                    .on_apply(move |values: &Vec<SharedString>| {
                        applied.set(format!(
                            "Applied: {}",
                            values
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .join(",")
                        ));
                    }),
            )
            .child(
                nsh_base::button()
                    .test_id("replace-fields")
                    .on_press(move || fields.set(vec!["new-field".into()]))
                    .child(text("Replace")),
            )
            .child(text(move || applied.get()))
    }

    #[test]
    fn field_picker_updates_props_keeps_draft_and_emits_selection() {
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(
            nsh_engine::Root::of::<PickerHarness>().translations(crate::i18n::translations()),
        ))
        .unwrap();
        app.wait_for_within("text:noise", Duration::from_secs(3))
            .unwrap();
        app.press("text:noise").unwrap();
        app.press("id:replace-fields").unwrap();
        app.wait_for_within("text:new-field", Duration::from_secs(3))
            .unwrap();
        app.press("text:/^(Apply|应用)$/").unwrap();
        app.wait_for_within("text:Applied: keep,noise", Duration::from_secs(3))
            .unwrap();
    }
}

/// A reusable selector with local draft state and an explicit apply event.
#[component]
fn FieldPickerPanel(
    props: FieldPickerPanelProps,
    cx: Scope<FieldPickerPanelEvent>,
) -> impl IntoElement {
    let selected = signal(
        props
            .initial_selected
            .into_iter()
            .map(|name| name.to_string())
            .collect::<BTreeSet<_>>(),
    );
    let query = signal(String::new());
    let shown = computed(move || {
        let query = query.get().trim().to_lowercase();
        props.fields.with(|fields| {
            fields
                .iter()
                .filter(|name| name.to_lowercase().contains(&query))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    view()
        .flex_1()
        .p_4()
        .gap_2()
        .child(chrome::field(query, crate::tr!("Search field names…")))
        .child(
            chrome::row()
                .child(chrome::button(
                    crate::i18n::ui_tr!("Select matching"),
                    move || {
                        selected.update(|set| {
                            set.extend(shown.get_untracked().iter().map(ToString::to_string))
                        })
                    },
                ))
                .child(chrome::button(
                    crate::i18n::ui_tr!("Deselect matching"),
                    move || {
                        selected.update(|set| {
                            for name in shown.get_untracked() {
                                set.remove(name.as_ref());
                            }
                        })
                    },
                )),
        )
        .child(
            list(
                move || shown.with(|v| v.len()),
                move |pos| {
                    chrome::checkbox(move || {
                        shown.with(|v| {
                            v.get(pos.index())
                                .is_some_and(|s| selected.with(|set| set.contains(s.as_ref())))
                        })
                    })
                    .on_change(move |checked: &bool| {
                        if let Some(name) = shown.with_untracked(|v| v.get(pos.index()).cloned()) {
                            selected.update(|set| {
                                if *checked {
                                    set.insert(name.to_string());
                                } else {
                                    set.remove(name.as_ref());
                                }
                            });
                        }
                    })
                    .child(text(move || {
                        shown.with(|v| v.get(pos.index()).cloned().unwrap_or_default())
                    }))
                },
            )
            .flex_1(),
        )
        .child(chrome::button(crate::i18n::ui_tr!("Apply"), move || {
            cx.emit(FieldPickerPanelEvent::Apply(selected.with_untracked(
                |set| set.iter().cloned().map(SharedString::from).collect(),
            )))
        }))
}
