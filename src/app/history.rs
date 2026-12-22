use super::*;
use crate::components::chrome::{self, ChromeSurface};

#[component]
pub(super) fn HistoryPanel() -> impl IntoElement {
    let app = super::context();
    let rows = each(
        move || app.history.get(),
        |e| e.id,
        move |entry, _| {
            let id = entry.get_untracked().id;
            nsh_base::button()
                .p_2()
                .gap_1()
                .items_start()
                .on_press(move || restore(app, id, None))
                .child(text(move || entry.with(|e| e.title.clone())))
                .child(
                    text(move || {
                        entry.with(|e| {
                            format!(
                                "{} · {} · {}",
                                e.kind.label(),
                                human_size(e.size),
                                rel_time(e.opened_at)
                            )
                        })
                    })
                    .text_xs(),
                )
        },
    );
    view()
        .test_id("history-panel")
        .chrome_surface()
        .w(px(280.))
        .flex_shrink_0()
        .border_r_1()
        .border_color(move || nsh_base::theme().border)
        .child(
            chrome::strip()
                .test_id("history-toolbar")
                .inherited_surface()
                .when(cfg!(target_os = "macos"), |bar| bar.h(px(36.)).pl(px(78.)))
                .child(text(crate::i18n::ui_tr!("History")).test_id("history-title"))
                .child(chrome::button(crate::i18n::ui_tr!("Clear"), move || {
                    app.history.set(vec![])
                })),
        )
        .child(scroll().flex_1().child(rows))
        .into_element()
}

fn rel_time(opened_at: Instant) -> String {
    let s = opened_at.elapsed().as_secs();
    match s {
        0..=5 => crate::tr!("Just now").to_string(),
        6..=59 => crate::tr!("%{count}s ago", count = s.to_string()).to_string(),
        _ if s < 3600 => crate::tr!("%{count}m ago", count = (s / 60).to_string()).to_string(),
        _ => crate::tr!("%{count}h ago", count = (s / 3600).to_string()).to_string(),
    }
}

pub fn human_size(size: usize) -> String {
    if size >= 1024 * 1024 {
        format!("{:.1} MB", size as f64 / 1048576.)
    } else if size >= 1024 {
        format!("{:.1} KB", size as f64 / 1024.)
    } else {
        format!("{size} B")
    }
}
