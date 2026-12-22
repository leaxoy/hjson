//! The installed monospace fonts the code-font setting lists.
use nsh_base::SelectItem;
use nsh_core::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// The value of the choice that clears `font_family` (the system's monospace font).
pub(super) const SYSTEM: &str = "";

#[derive(Default)]
struct Catalog {
    families: Vec<String>,
}

static LOADING: AtomicBool = AtomicBool::new(false);

/// Family names of the installed monospace fonts, sorted ignoring case.
pub(super) fn monospace_families() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let mut families: Vec<String> = db
        .faces()
        .filter(|face| face.monospaced)
        .flat_map(|face| face.families.iter().map(|(name, _)| name.clone()))
        .collect();
    families.sort_by_key(|name| name.to_lowercase());
    families.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    families
}

/// Starts loading the catalog once per process; the list fills in when it is done.
pub(super) fn ensure_loaded() {
    if LOADING.swap(true, Ordering::AcqRel) {
        return;
    }
    spawn(async move {
        if let Ok(families) = crate::error::off_thread(monospace_families).await {
            global::<Catalog>().set(Catalog { families });
        } else {
            LOADING.store(false, Ordering::Release);
        }
    });
}

/// The system's monospace font, then every installed monospace family.
pub(super) fn items() -> Vec<SelectItem> {
    let mut items = vec![SelectItem::new(
        SYSTEM,
        crate::i18n::ui_tr!("settings.font_follow_system")(),
    )];
    items.extend(
        global::<Catalog>()
            .with(|catalog| catalog.families.iter().cloned().collect::<Vec<_>>())
            .into_iter()
            .map(|family| SelectItem::new(family.clone(), family)),
    );
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monospace_families_are_sorted_and_unique() {
        let families = monospace_families();
        assert!(!families.is_empty());
        let folded: Vec<String> = families.iter().map(|name| name.to_lowercase()).collect();
        let mut sorted = folded.clone();
        sorted.sort();
        assert_eq!(folded, sorted);
        sorted.dedup();
        assert_eq!(folded, sorted);
    }
}
