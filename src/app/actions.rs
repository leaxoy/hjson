use super::*;
use crate::components::source_menu::{self, LoadMethod};

pub(super) fn init(app: HJsonApp) {
    // Fullscreen shortcuts are owned by NSH's native platform, not rebound here.
    on_key("mod+t", move |_| app.new_tab());
    on_key("mod+w", move |_| app.close(app.active.get_untracked()));
    on_key("mod+d", move |_| app.new_diff(None));
    on_key("mod+o", move |_| {
        source_menu::load(app, LoadMethod::PickFile, None)
    });
    on_key("mod+shift+v", move |_| {
        source_menu::load(app, LoadMethod::Clipboard, None)
    });
    on_key("mod+l", move |_| source_menu::open_input(app, None, true));
    on_key("mod+i", move |_| source_menu::open_input(app, None, false));
    on_key("mod+shift+s", move |_| {
        source_menu::load(app, LoadMethod::Sample, None)
    });
    on_key("mod+shift+h", move |_| {
        app.history_open.update(|v| *v = !*v)
    });
    on_key("mod+,", move |_| app.open_settings());
    on_key("mod+shift+]", move |_| app.step_tab(1));
    on_key("mod+shift+[", move |_| app.step_tab(-1));
    on_key("mod+=", move |_| crate::views::settings::zoom_in());
    on_key("mod+-", move |_| crate::views::settings::zoom_out());
    on_key("mod+0", move |_| crate::views::settings::reset_zoom());
    for n in 1..=9 {
        on_key(&format!("mod+{n}"), move |_| {
            app.tabs.with_untracked(|tabs| {
                if let Some(tab) = tabs.get(n - 1) {
                    app.active.set(tab.id);
                }
            })
        });
    }
    on_key("mod+f", move |_| {
        if let Some(Tab {
            page: TabPage::Doc(doc),
            ..
        }) = app.current()
        {
            doc.search_ref.focus();
        }
    });
    on_key("mod+shift+e", move |_| {
        if let Some(Tab {
            page: TabPage::Doc(doc),
            ..
        }) = app.current()
        {
            doc.expand_all();
        }
    });
    on_key("mod+shift+c", move |_| {
        if let Some(Tab {
            page: TabPage::Doc(doc),
            ..
        }) = app.current()
        {
            doc.collapse_all();
        }
    });
    on_key("mod+[", move |_| {
        if let Some(Tab {
            page: TabPage::Diff(diff),
            ..
        }) = app.current()
        {
            diff.jump(-1);
        }
    });
    on_key("mod+]", move |_| {
        if let Some(Tab {
            page: TabPage::Diff(diff),
            ..
        }) = app.current()
        {
            diff.jump(1);
        }
    });
}
