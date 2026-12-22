//! App-owned tabs and session history, independent of native view handles.
use crate::{
    document::{LoadedDocument, SourceKind},
    json_model::JsonTree,
    views::{diff::DiffState, doc::DocState},
};

use nsh_core::prelude::*;
use std::{sync::Arc, time::Instant};

mod actions;
mod documents;
pub(crate) mod history;
mod home;
pub mod menu;
mod render;
mod system_open;
mod tabs;

pub(crate) use documents::*;

#[derive(Clone)]
pub(crate) enum TabPage {
    Home,
    Doc(DocState),
    Diff(DiffState),
}

#[derive(Clone)]
pub(crate) struct Tab {
    pub owner: Owner,
    pub id: u64,
    pub title: Signal<String>,
    pub page: TabPage,
}

#[derive(Clone)]
pub struct DocEntry {
    pub id: u64,
    pub title: String,
    pub kind: SourceKind,
    pub url: Option<String>,
    pub text: String,
    pub parsed: std::sync::Weak<JsonTree>,
    pub size: usize,
    pub preview: String,
    pub opened_at: Instant,
}

#[derive(Clone, Copy)]
pub(crate) struct HJsonApp {
    pub owner: Owner,
    pub tabs: Signal<Vec<Tab>>,
    pub active: Signal<u64>,
    pub history: Signal<Vec<DocEntry>>,
    pub history_open: Signal<bool>,
    pub status: Signal<String>,
    pub settings_open: Signal<bool>,
    pub settings_window: Signal<Option<nsh_core::element::desktop::WindowRef>>,
    pub next_id: Signal<u64>,
    pub window_open: Signal<bool>,
    pub window: Signal<Option<nsh_core::element::desktop::WindowRef>>,
}

impl HJsonApp {
    fn new() -> Self {
        let (owner, title) =
            nsh_core::element::reactive::create_root(|| signal(crate::tr!("Home").to_string()));
        let home = Tab {
            owner,
            id: 1,
            title,
            page: TabPage::Home,
        };
        Self {
            owner: Owner::current(),
            tabs: signal_with(vec![home], SignalEquals::Never),
            active: signal(1),
            history: signal_with(Vec::new(), SignalEquals::Never),
            history_open: signal(false),
            status: signal(String::new()),
            settings_open: signal(false),
            settings_window: signal(None),
            next_id: signal(1),
            window_open: signal(true),
            window: signal(None),
        }
    }

    pub(crate) fn id(self) -> u64 {
        let mut id = 0;
        self.next_id.update(|n| {
            *n += 1;
            id = *n;
        });
        id
    }

    pub(crate) fn current(self) -> Option<Tab> {
        self.tabs.with_untracked(|tabs| {
            tabs.iter()
                .find(|tab| tab.id == self.active.get_untracked())
                .cloned()
        })
    }

    pub(crate) fn loaded(self, document: LoadedDocument, target: Option<documents::LoadSlot>) {
        self.owner.run(|| documents::loaded(self, document, target));
    }

    pub(crate) fn open_settings(self) {
        if self.settings_open.get_untracked() {
            if let Some(window) = self.settings_window.get_untracked() {
                window.focus();
            }
        } else {
            self.settings_open.set(true);
        }
    }

    pub(crate) fn error(self, error: impl ToString) {
        self.status
            .set(crate::error::AppError::plain(error.to_string()).message());
    }
}

/// App containers use context; reusable controls expose Props and events.
pub(crate) fn context() -> HJsonApp {
    use_context().expect("HJsonApp context must be provided by the application root")
}

pub(crate) fn root() -> AnyElement {
    crate::views::settings::init();
    let app = HJsonApp::new();
    provide_context(app);
    cleanup(move || {
        for tab in app.tabs.get_untracked() {
            tab.owner.dispose();
        }
    });
    system_open::listen(app);
    menu::init(app);
    nsh_core::element::desktop::on_reopen(move || {
        app.window_open.set(true);
        if let Some(window) = app.window.get_untracked() {
            window.focus();
        }
    });
    let main = nsh_core::element::desktop::window()
        .id("main")
        .title("HJson — JSON Viewer")
        .default_size(size(px(1280.), px(860.)))
        .attributes(move || {
            let mut a = nsh_core::desktop::WindowAttributes::default();
            a.transparent = Some(crate::components::chrome::glass_enabled());
            a.min_size = Some(Some(size(px(900.), px(600.))));
            #[cfg(target_os = "macos")]
            {
                let mut title_bar = nsh_core::desktop::TitleBarOptions::default();
                title_bar.style = nsh_core::desktop::TitleBarStyle::Hidden;
                title_bar.height = Some(px(36.));
                a.title_bar = Some(title_bar);
            }
            a
        })
        .open(move || app.window_open.get())
        .on_open_change(move |event| app.window_open.set(event.open))
        .content(move || {
            app.window
                .set(Some(nsh_core::element::desktop::current_window()));
            actions::init(app);
            render::app_shell()
        });
    // A sibling native window: never hides or remounts the document pages.
    view()
        .child(main)
        .child(crate::views::settings::settings_window())
        .into_element()
}

impl PartialEq for Tab {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialEq for DocEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
