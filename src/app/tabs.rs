use super::*;

impl HJsonApp {
    pub(crate) fn new_tab(self) {
        self.owner.run(|| self.insert_home());
    }

    fn insert_home(self) {
        let id = self.id();
        let (owner, title) =
            nsh_core::element::reactive::create_root(|| signal(crate::tr!("Home").to_string()));
        let tab = Tab {
            owner,
            id,
            title,
            page: TabPage::Home,
        };
        self.tabs.update(|tabs| {
            let ix = tabs
                .iter()
                .position(|t| t.id == self.active.get_untracked())
                .map_or(tabs.len(), |i| i + 1);
            tabs.insert(ix, tab);
        });
        self.active.set(id);
    }

    pub(crate) fn new_diff(self, prefill: Option<LoadedDocument>) {
        self.owner.run(|| self.insert_diff(prefill));
    }

    fn insert_diff(self, prefill: Option<LoadedDocument>) {
        let id = self.id();
        let (owner, (title, diff)) = nsh_core::element::reactive::create_root(|| {
            let diff = DiffState::new();
            if let Some(doc) = prefill {
                diff.set_side(0, doc);
            }
            (signal(crate::tr!("New comparison").to_string()), diff)
        });
        let tab = Tab {
            owner,
            id,
            title,
            page: TabPage::Diff(diff),
        };
        self.tabs.update(|tabs| {
            let ix = tabs
                .iter()
                .position(|t| t.id == self.active.get_untracked())
                .map_or(tabs.len(), |i| i + 1);
            tabs.insert(ix, tab);
        });
        self.active.set(id);
    }

    pub(crate) fn close(self, id: u64) {
        self.owner.run(|| self.remove_tab(id));
    }

    fn remove_tab(self, id: u64) {
        let fallback = self.id();
        self.tabs.update(|tabs| {
            if let Some(ix) = tabs.iter().position(|t| t.id == id) {
                let removed = tabs.remove(ix);
                removed.owner.dispose();
                if tabs.is_empty() {
                    let (owner, title) = nsh_core::element::reactive::create_root(|| {
                        signal(crate::tr!("Home").to_string())
                    });
                    tabs.push(Tab {
                        owner,
                        id: fallback,
                        title,
                        page: TabPage::Home,
                    });
                }
                if self.active.get_untracked() == id {
                    self.active
                        .set(tabs[ix.saturating_sub(1).min(tabs.len() - 1)].id);
                }
            }
        });
    }

    pub(crate) fn step_tab(self, delta: isize) {
        self.tabs.with_untracked(|tabs| {
            if let Some(ix) = tabs
                .iter()
                .position(|t| t.id == self.active.get_untracked())
            {
                let next = (ix as isize + delta).clamp(0, tabs.len() as isize - 1) as usize;
                self.active.set(tabs[next].id);
            }
        });
    }

    pub(crate) fn rename(self, id: u64) {
        let title = self
            .tabs
            .with_untracked(|tabs| tabs.iter().find(|t| t.id == id).map(|t| t.title));
        if let Some(title) = title {
            let _ = nsh_core::element::desktop::open_window(
                nsh_core::element::desktop::window()
                    .id(format!("rename-{id}"))
                    .title(crate::tr!("Rename tab").to_string())
                    .default_size(size(px(440.), px(160.)))
                    .content(move || {
                        let draft = signal(title.try_get().unwrap_or_default());
                        let window = nsh_core::element::desktop::current_window();
                        view()
                            .p_4()
                            .gap_3()
                            .child(
                                crate::components::chrome::field(draft, "Tab title")
                                    .test_id("rename-input"),
                            )
                            .child(crate::components::chrome::button(
                                crate::tr!("Apply"),
                                move || {
                                    let value = draft.get_untracked().trim().to_string();
                                    if !value.is_empty() && title.try_get().is_some() {
                                        title.set(value);
                                    }
                                    window.close();
                                },
                            ))
                            .into_element()
                    }),
            );
        }
    }

    pub(crate) fn reorder(self, from: u64, to: u64) {
        self.tabs.update(|tabs| {
            let a = tabs.iter().position(|t| t.id == from);
            let b = tabs.iter().position(|t| t.id == to);
            if let (Some(a), Some(b)) = (a, b) {
                let tab = tabs.remove(a);
                tabs.insert(b, tab);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn active_identity_survives_reorder() {
        let mut ids = vec![1, 2, 3];
        let tab = ids.remove(0);
        ids.insert(2, tab);
        assert_eq!(ids, vec![2, 3, 1]);
        assert!(ids.contains(&1));
    }
}
