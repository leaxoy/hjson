//! Every import source uses the same asynchronous load boundary.
use crate::{
    app::{HJsonApp, LoadSlot},
    components::chrome,
    document,
    error::{AppError, off_thread},
};

use nsh_core::element::desktop::{MenuItem, popup_menu};

use nsh_core::file_dialog::{FileFilter, OpenDialog, SaveDialog};

use nsh_core::prelude::*;

#[derive(Clone)]
pub(crate) enum LoadMethod {
    Clipboard,
    PickFile,
    FetchUrl { url: String, title: Option<String> },
    Manual(String),
    Sample,
    History(u64),
}

pub(crate) fn load(app: HJsonApp, method: LoadMethod, target: Option<LoadSlot>) {
    app.owner.run(|| run_load(app, method, target));
}

fn run_load(app: HJsonApp, method: LoadMethod, target: Option<LoadSlot>) {
    let target = target.or_else(|| {
        app.current().and_then(|t| {
            matches!(t.page, crate::app::TabPage::Home).then_some(LoadSlot::Replace(t.id))
        })
    });
    spawn(async move {
        let result = match method {
            LoadMethod::Clipboard => {
                let title = document::SourceKind::Clipboard.default_title().to_string();
                let text = clipboard_text().await;
                off_thread(move || document::from_clipboard(text, title))
                    .await
                    .and_then(|result| result)
            }
            LoadMethod::PickFile => {
                match pick_paths(OpenDialog::files().filter(FileFilter::new("JSON", ["json"])))
                    .await
                {
                    Ok(Some(paths)) => {
                        if let Some(path) = paths.into_iter().next() {
                            off_thread(move || document::from_file(path))
                                .await
                                .and_then(|result| result)
                        } else {
                            return;
                        }
                    }
                    Ok(None) => return,
                    Err(error) => Err(AppError::open_file(error)),
                }
            }
            LoadMethod::Manual(text) => {
                let title = document::SourceKind::Manual.default_title().to_string();
                off_thread(move || document::from_manual(text, title))
                    .await
                    .and_then(|result| result)
            }
            LoadMethod::Sample => {
                document::from_sample(document::SourceKind::Sample.default_title().to_string())
            }
            LoadMethod::History(id) => {
                crate::app::restore(app, id, target);
                return;
            }
            LoadMethod::FetchUrl { url, title } => {
                app.status
                    .set(crate::tr!("Requesting %{url} …", url = url.clone()).to_string());
                document::from_url(url, title).await
            }
        };
        match result {
            Ok(doc) => app.loaded(doc, target),
            Err(error) => app.error(error.message()),
        }
    });
}

pub(crate) fn menu(app: HJsonApp, target: Option<LoadSlot>, url: Option<String>) {
    let mut items = vec![
        MenuItem::new(crate::tr!("Paste JSON").to_string())
            .on_select(move || load(app, LoadMethod::Clipboard, target)),
        MenuItem::new(crate::tr!("Open file").to_string())
            .on_select(move || load(app, LoadMethod::PickFile, target)),
        MenuItem::new(crate::tr!("Manual input").to_string())
            .on_select(move || open_input(app, target, false)),
        MenuItem::new(crate::tr!("Fetch from URL").to_string())
            .on_select(move || open_input(app, target, true)),
        MenuItem::new(crate::tr!("Sample document").to_string())
            .on_select(move || load(app, LoadMethod::Sample, target)),
    ];
    if let Some(url) = url {
        items.push(
            MenuItem::new(crate::tr!("Reload").to_string()).on_select(move || {
                load(
                    app,
                    LoadMethod::FetchUrl {
                        url: url.clone(),
                        title: None,
                    },
                    target,
                )
            }),
        );
    }
    let history = app.history.with_untracked(|items| {
        items
            .iter()
            .map(|e| {
                let id = e.id;
                MenuItem::new(e.title.clone())
                    .on_select(move || load(app, LoadMethod::History(id), target))
            })
            .collect::<Vec<_>>()
    });
    if !history.is_empty() {
        items.push(MenuItem::submenu(
            crate::tr!("History").to_string(),
            history,
        ));
    }
    drop(popup_menu(items));
}

pub(crate) fn open_input(app: HJsonApp, target: Option<LoadSlot>, url: bool) {
    let id = app.id();
    let _ = nsh_core::element::desktop::open_window(
        nsh_core::element::desktop::window()
            .id(format!("input-{id}"))
            .title(if url {
                crate::tr!("Fetch from URL").to_string()
            } else {
                crate::tr!("Manual input").to_string()
            })
            .default_size(size(px(620.), px(440.)))
            .content(move || {
                let window = nsh_core::element::desktop::current_window();
                import_form()
                    .url_mode(url)
                    .on_submit(move |event: &ImportFormEvent| {
                        let ImportFormEvent::Submit { text, title } = event;
                        load(
                            app,
                            if url {
                                LoadMethod::FetchUrl {
                                    url: text.to_string(),
                                    title: (!title.is_empty()).then(|| title.to_string()),
                                }
                            } else {
                                LoadMethod::Manual(text.to_string())
                            },
                            target,
                        );
                        // Loading is app-owned and survives closing the form component.
                        window.close();
                    })
            }),
    );
}

#[derive(Clone, PartialEq, Props)]
struct ImportFormProps {
    url_mode: bool,
}

#[derive(Event)]
enum ImportFormEvent {
    Submit {
        text: SharedString,
        title: SharedString,
    },
}

/// Owns the temporary inputs, not application loading or window lifetime.
#[component]
fn ImportForm(props: ImportFormProps, cx: Scope<ImportFormEvent>) -> impl IntoElement {
    let value = signal(String::new());
    let title = signal(String::new());
    let content = if props.url_mode {
        chrome::field(value, "https://api.example.com/data.json")
            .test_id("url-input")
            .into_element()
    } else {
        crate::components::json_text::editor(value, &component_ref())
            .read_only(false)
            .test_id("manual-editor")
            .into_element()
    };
    view()
        .flex_1()
        .p_4()
        .gap_3()
        .child(content)
        .child(chrome::field(title, crate::tr!("Optional: tab title")).test_id("import-title"))
        .child(chrome::button(crate::i18n::ui_tr!("Open"), move || {
            cx.emit(ImportFormEvent::Submit {
                text: value.get_untracked().into(),
                title: title.get_untracked().into(),
            });
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[component]
    fn FormHarness() -> impl IntoElement {
        let submitted = signal(String::new());
        view()
            .flex_1()
            .min_h_0()
            .child(
                import_form()
                    .url_mode(true)
                    .on_submit(move |event: &ImportFormEvent| {
                        let ImportFormEvent::Submit { text, title } = event;
                        submitted.set(format!("Submitted: {text} / {title}"));
                    }),
            )
            .child(text(move || submitted.get()))
    }

    #[test]
    fn import_form_emits_values_without_loading_or_closing_a_window() {
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(
            nsh_engine::Root::of::<FormHarness>().translations(crate::i18n::translations()),
        ))
        .unwrap();
        app.wait_for_within("id:url-input", Duration::from_secs(3))
            .unwrap();
        app.type_text("id:url-input", "https://example.com/data.json")
            .unwrap();
        app.type_text("id:import-title", "Custom").unwrap();
        app.press("text:/^(Open|打开)$/").unwrap();
        app.wait_for_within(
            "text:Submitted: https://example.com/data.json / Custom",
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(app.screen().count("id:url-input").unwrap(), 1);
    }
}

pub(crate) fn export(app: HJsonApp, text: String, name: String) {
    app.owner.run(|| {
        spawn(async move {
            match pick_save_path(
                SaveDialog::new()
                    .file_name(name)
                    .filter(FileFilter::new("JSON", ["json"])),
            )
            .await
            {
                Ok(Some(path)) => {
                    let saved = off_thread(move || std::fs::write(path, text))
                        .await
                        .and_then(|result| result.map_err(AppError::save));
                    if let Err(error) = saved {
                        app.error(error.message());
                    }
                }
                Ok(None) => {}
                Err(error) => app.error(AppError::save(error).message()),
            }
        });
    });
}
