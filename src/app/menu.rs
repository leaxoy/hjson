//! Native NSH menus; standard edit and window roles come from the platform.
use super::*;
use crate::components::source_menu::{self, LoadMethod};

use nsh_core::element::desktop::{MenuItem, set_application_menu};

fn about() {
    use nsh_core::element::desktop::{current_window, open_window, window};
    let _ = open_window(window().id("about").title(crate::tr!("About HJson").to_string())
        .default_size(size(px(480.), px(240.))).content(|| {
            let window = current_window();
            view().p_4().gap_4().child(text(crate::tr!("About HJson")).text_xl())
                .child(text(crate::tr!(
                    "Version %{version}\nA JSON viewer and structure comparer. Everything is parsed and compared locally — your data never leaves this machine.",
                    version = env!("CARGO_PKG_VERSION")
                )))
                .child(crate::components::chrome::button(crate::tr!("Close"), move || window.close()))
                .into_element()
        }));
}

pub(super) fn init(app: HJsonApp) {
    effect(move || {
        let settings = crate::views::settings::settings();
        set_application_menu(Some(vec![
            MenuItem::submenu(
                "HJson",
                vec![
                    MenuItem::new(crate::tr!("About HJson").to_string()).on_select(about),
                    MenuItem::separator(),
                    MenuItem::new(crate::tr!("Settings…").to_string())
                        .shortcut("mod+,")
                        .on_select(move || app.open_settings()),
                ],
            ),
            MenuItem::submenu(
                crate::tr!("File").to_string(),
                vec![
                    MenuItem::new(crate::tr!("New tab").to_string())
                        .on_select(move || app.new_tab()),
                    MenuItem::new(crate::tr!("New comparison").to_string())
                        .on_select(move || app.new_diff(None)),
                    MenuItem::new(crate::tr!("Open file…").to_string())
                        .on_select(move || source_menu::load(app, LoadMethod::PickFile, None)),
                    MenuItem::new(crate::tr!("Paste JSON").to_string())
                        .on_select(move || source_menu::load(app, LoadMethod::Clipboard, None)),
                    MenuItem::new(crate::tr!("Close tab").to_string())
                        .on_select(move || app.close(app.active.get_untracked())),
                ],
            ),
            MenuItem::submenu(
                crate::tr!("View").to_string(),
                vec![
                    MenuItem::new(crate::tr!("Previous tab").to_string())
                        .on_select(move || app.step_tab(-1)),
                    MenuItem::new(crate::tr!("Next tab").to_string())
                        .on_select(move || app.step_tab(1)),
                    MenuItem::separator(),
                    MenuItem::new(crate::tr!("Filter the tree…").to_string()).on_select(
                        move || {
                            if let Some(Tab {
                                page: TabPage::Doc(doc),
                                ..
                            }) = app.current()
                            {
                                doc.search_ref.focus();
                            }
                        },
                    ),
                    MenuItem::new(crate::tr!("Previous change").to_string()).on_select(move || {
                        if let Some(Tab {
                            page: TabPage::Diff(diff),
                            ..
                        }) = app.current()
                        {
                            diff.jump(-1);
                        }
                    }),
                    MenuItem::new(crate::tr!("Next change").to_string()).on_select(move || {
                        if let Some(Tab {
                            page: TabPage::Diff(diff),
                            ..
                        }) = app.current()
                        {
                            diff.jump(1);
                        }
                    }),
                    MenuItem::separator(),
                    MenuItem::new(crate::tr!("History").to_string())
                        .on_select(move || app.history_open.update(|v| *v = !*v)),
                    MenuItem::new(crate::tr!("Show line numbers").to_string())
                        .checked(settings.with(|s| s.line_numbers))
                        .on_select(|| {
                            crate::views::settings::update_settings(|s| {
                                s.line_numbers = !s.line_numbers
                            })
                        }),
                    MenuItem::new(crate::tr!("Expand all").to_string()).on_select(move || {
                        if let Some(Tab {
                            page: TabPage::Doc(doc),
                            ..
                        }) = app.current()
                        {
                            doc.expand_all();
                        }
                    }),
                    MenuItem::new(crate::tr!("Collapse all").to_string()).on_select(move || {
                        if let Some(Tab {
                            page: TabPage::Doc(doc),
                            ..
                        }) = app.current()
                        {
                            doc.collapse_all();
                        }
                    }),
                ],
            ),
        ]));
    });
}
