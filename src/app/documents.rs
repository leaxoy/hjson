use super::*;

#[derive(Clone, Copy)]
pub(crate) enum LoadSlot {
    Replace(u64),
    Diff(u64, usize),
}

pub(crate) fn loaded(app: HJsonApp, document: LoadedDocument, target: Option<LoadSlot>) {
    if let Some(target) = target {
        let id = match target {
            LoadSlot::Replace(id) | LoadSlot::Diff(id, _) => id,
        };
        if !app
            .tabs
            .with_untracked(|tabs| tabs.iter().any(|t| t.id == id))
        {
            return;
        }
    }
    let id = app.id();
    let entry = DocEntry {
        id,
        title: document.title.clone(),
        kind: document.kind,
        url: document.url.clone(),
        size: document.text.len(),
        preview: document
            .text
            .replace(['\n', '\r', '\t'], " ")
            .chars()
            .take(96)
            .collect(),
        text: document.text.clone(),
        parsed: Arc::downgrade(&document.parsed),
        opened_at: Instant::now(),
    };
    app.history.update(|items| {
        items.insert(0, entry);
        items.truncate(50);
    });
    match target {
        Some(LoadSlot::Diff(tab_id, side)) => {
            let page = app.tabs.with_untracked(|tabs| {
                tabs.iter()
                    .find(|tab| tab.id == tab_id)
                    .map(|t| t.page.clone())
            });
            if let Some(TabPage::Diff(diff)) = page {
                diff.set_side(side, document);
            }
        }
        _ => {
            let (owner, (title, page)) = nsh_core::element::reactive::create_root(|| {
                (
                    signal(document.title.clone()),
                    TabPage::Doc(DocState::new(document)),
                )
            });
            let tab = Tab {
                owner,
                id,
                title,
                page,
            };
            let active = id;
            app.tabs.update(|tabs| {
                let ix = match target {
                    Some(LoadSlot::Replace(old)) => tabs.iter().position(|t| t.id == old),
                    _ => tabs.iter().position(|t| {
                        t.id == app.active.get_untracked() && matches!(t.page, TabPage::Home)
                    }),
                };
                if let Some(ix) = ix {
                    let old = std::mem::replace(&mut tabs[ix], tab);
                    old.owner.dispose();
                } else {
                    let ix = tabs
                        .iter()
                        .position(|t| t.id == app.active.get_untracked())
                        .map_or(tabs.len(), |ix| ix + 1);
                    tabs.insert(ix, tab);
                }
            });
            app.active.set(active);
        }
    }
    app.status.set(String::new());
}

pub(crate) fn restore(app: HJsonApp, id: u64, target: Option<LoadSlot>) {
    let entry = app
        .history
        .with_untracked(|items| items.iter().find(|item| item.id == id).cloned());
    if let Some(e) = entry {
        match crate::document::from_history(e.kind, e.title, e.text, e.url, e.parsed.upgrade()) {
            Ok(doc) => app.loaded(doc, target),
            Err(err) => app.error(err.message()),
        }
    }
}
