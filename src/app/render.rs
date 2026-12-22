use super::*;
use crate::components::{
    chrome,
    icons::{self, Icon},
};

use chrome::ChromeSurface;

#[component]
pub(super) fn AppShell() -> impl IntoElement {
    let app = super::context();
    let settings = crate::views::settings::settings();
    let tabs = each(
        move || app.tabs.get(),
        |t| t.id,
        move |tab, _| {
            let t = tab.get_untracked();
            let id = t.id;
            let title = t.title;
            let glyph = match t.page {
                TabPage::Home => Icon::Home,
                TabPage::Doc(doc) => icons::source(doc.kind),
                TabPage::Diff(_) => Icon::Compare,
            };
            let is_home = matches!(t.page, TabPage::Home);
            let tab = nsh_base::tab()
                .test_id(&format!("document-tab-{id}"))
                .selected(move || app.active.get() == id)
                .accessibility_label(move || Some(SharedString::from(title.get())))
                .on_press(move |_: &()| app.active.set(id))
                .flex_row()
                .items_center()
                .gap(px(4.))
                .h(px(32.))
                .px(px(10.))
                .rounded_t(px(8.))
                .max_w(px(240.))
                .min_w(px(110.))
                .bg(move || {
                    if app.active.get() == id {
                        chrome::background()
                    } else {
                        chrome::inactive_tab_background()
                    }
                })
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .flex_1()
                        .min_w_0()
                        .h(px(32.))
                        .test_id(&format!("document-tab-label-{id}"))
                        .window_drag(false)
                        // Rename is an app action, not part of NSH Tab's API.
                        .on_press(move |event: &PressEvent| {
                            app.active.set(id);
                            if event.clicks == 2 {
                                app.rename(id);
                            }
                        })
                        .child(icons::icon(glyph).w(px(14.)).h(px(14.)))
                        .child(text(move || title.get()).truncate().text_size(px(13.))),
                )
                .child(when(
                    move || app.tabs.with(|tabs| tabs.len() > 1) || !is_home,
                    move || {
                        chrome::icon_button(
                            Icon::Close,
                            crate::i18n::ui_tr!("Close tab"),
                            || false,
                            move || app.close(id),
                        )
                        .test_id(&format!("document-tab-close-{id}"))
                    },
                ))
                .on_context_menu(move |_: &ContextMenuEvent| {
                    use nsh_core::element::desktop::{MenuItem, popup_menu};
                    let mut items = vec![
                        MenuItem::new(crate::tr!("Close tab").to_string())
                            .on_select(move || app.close(id)),
                        MenuItem::new(crate::tr!("Rename tab").to_string())
                            .on_select(move || app.rename(id)),
                    ];
                    for dest in app.tabs.get_untracked() {
                        let to = dest.id;
                        if to != id {
                            items.push(
                                MenuItem::new(format!(
                                    "Move before {}",
                                    dest.title.get_untracked()
                                ))
                                .on_select(move || app.reorder(id, to)),
                            );
                        }
                    }
                    drop(popup_menu(items));
                })
                .into_element();
            // NSH Tab owns navigation/semantics; this thin wrapper adds app-specific DnD.
            view()
                .test_id(&format!("document-tab-drag-{id}"))
                .drag_value(nsh_core::drag::DragValue::new(id))
                .on_drop(move |event: &DragEvent| {
                    if let Some(from) = event.value.downcast_ref::<u64>() {
                        app.reorder(*from, id);
                    }
                })
                .child(tab)
                .into_element()
        },
    );
    let bar = chrome::row()
        .test_id("tab-bar")
        .h(px(36.))
        .px(px(8.))
        .when(cfg!(target_os = "macos"), |bar| {
            bar.pl(move || px(if app.history_open.get() { 8. } else { 78. }))
        })
        .gap(px(4.))
        .flex_shrink_0()
        .chrome_surface()
        .window_drag(true)
        .child(
            chrome::icon_toggle(
                Icon::PanelLeft,
                crate::i18n::ui_tr!("History"),
                move || app.history_open.get(),
                move || app.history_open.update(|v| *v = !*v),
            )
            .test_id("toggle-history"),
        )
        .child(
            scroll().horizontal().min_w_0().flex_1().child(
                nsh_base::tabs()
                    .test_id("document-tabs")
                    .orientation(nsh_core::geometry::Axis::Horizontal)
                    .flex_row()
                    .items_center()
                    .h(px(32.))
                    .accessibility_label("Documents")
                    .child(tabs),
            ),
        )
        .child(
            chrome::icon_button(
                Icon::Settings,
                crate::i18n::ui_tr!("Settings…"),
                move || app.settings_open.get(),
                move || app.open_settings(),
            )
            .test_id("settings-button"),
        )
        .child(
            chrome::icon_button(
                Icon::Compare,
                crate::i18n::ui_tr!("New comparison"),
                || false,
                move || app.new_diff(None),
            )
            .test_id("new-comparison"),
        )
        .child(
            chrome::icon_button(
                Icon::Plus,
                crate::i18n::ui_tr!("New tab"),
                || false,
                move || app.new_tab(),
            )
            .test_id("new-tab"),
        );
    // Keep inactive pages mounted: editors retain undo, cursor and scroll state.
    let pages = each(
        move || app.tabs.get(),
        |t| t.id,
        move |tab, _| {
            let t = tab.get_untracked();
            let id = t.id;
            // The keyed region keeps each page mounted. State remains owned by
            // the tab; the components own only their view effects and controls.
            let content = match t.page {
                TabPage::Home => super::home::home_page()
                    .on_import(move |action: &super::home::ImportAction| {
                        super::home::import(app, *action)
                    })
                    .into_element(),
                TabPage::Doc(doc) => {
                    provide_context(doc);
                    crate::views::doc::document_page().tab_id(id).into_element()
                }
                TabPage::Diff(diff) => {
                    provide_context(diff);
                    crate::views::diff::comparison_page()
                        .tab_id(id)
                        .into_element()
                }
            };
            view()
                .flex_1()
                .min_h_0()
                .app_class(move || {
                    if app.active.get() == id {
                        None
                    } else {
                        Some(SharedString::from("hidden"))
                    }
                })
                .child(content)
        },
    );
    view()
        .flex_1()
        .flex_row()
        .min_h_0()
        .bg(chrome::window_background)
        .text_color(chrome::foreground)
        .text_size(move || px(settings.with(|s| s.ui_rem() * 0.8125)))
        .child(when(
            move || app.history_open.get(),
            super::history::history_panel,
        ))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(bar)
                .child(view().flex_1().min_h_0().child(pages))
                .child(when(
                    move || !app.status.get().is_empty(),
                    move || chrome::status(move || SharedString::from(app.status.get())),
                )),
        )
        .into_element()
}
