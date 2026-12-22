use serde_json::Value;
use std::collections::BTreeSet;

/// Literal object keys from both documents, including properties under arrays
/// and exempt parents. Never collect array indices or string values.
pub(super) fn collect_field_names(value: &Value, fields: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (name, value) in map {
                fields.insert(name.clone());
                collect_field_names(value, fields);
            }
        }
        Value::Array(items) => {
            for value in items {
                collect_field_names(value, fields);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
struct FieldSelection {
    fields: Vec<String>,
    search_names: Vec<String>,
    visible: Vec<usize>,
    selected: BTreeSet<String>,
}

#[cfg(test)]
impl FieldSelection {
    fn new(mut fields: BTreeSet<String>, selected: BTreeSet<String>) -> Self {
        fields.extend(selected.iter().cloned());
        let fields: Vec<_> = fields.into_iter().collect();
        Self {
            search_names: fields.iter().map(|name| name.to_lowercase()).collect(),
            visible: (0..fields.len()).collect(),
            fields,
            selected,
        }
    }

    fn filter(&mut self, query: &str) {
        let query = query.trim().to_lowercase();
        self.visible = self
            .search_names
            .iter()
            .enumerate()
            .filter_map(|(ix, name)| name.contains(&query).then_some(ix))
            .collect();
    }

    fn set_checked(&mut self, ix: usize, checked: bool) {
        if let Some(name) = self.fields.get(ix) {
            if checked {
                self.selected.insert(name.clone());
            } else {
                self.selected.remove(name);
            }
        }
    }

    fn set_visible_checked(&mut self, checked: bool) {
        for &ix in &self.visible {
            if checked {
                self.selected.insert(self.fields[ix].clone());
            } else {
                self.selected.remove(&self.fields[ix]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_are_recursive_unique_literal_keys_from_both_sides() {
        let mut fields = BTreeSet::new();
        collect_field_names(
            &serde_json::json!({"root":{"key1":1,"key2":{"key1":2}},"list":[{"名字":1,"":2}],"a,b":1," a ":1}),
            &mut fields,
        );
        collect_field_names(
            &serde_json::json!({"only_b":true,"literal":"not_a_key","0":0}),
            &mut fields,
        );
        assert_eq!(
            fields,
            [
                "", " a ", "0", "a,b", "key1", "key2", "list", "literal", "only_b", "root", "名字"
            ]
            .into_iter()
            .map(str::to_owned)
            .collect()
        );
    }

    #[test]
    fn search_is_case_insensitive_but_selection_remains_exact() {
        let mut selection = FieldSelection::new(
            ["Key1", "key1", "key10", "名字"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            BTreeSet::new(),
        );
        selection.filter(" KEY1 ");
        assert_eq!(selection.visible.len(), 3);
        selection.set_checked(0, true);
        assert!(selection.selected.contains("Key1"));
        assert!(!selection.selected.contains("key1"));
        selection.filter("名字");
        assert_eq!(selection.visible.len(), 1);
        assert!(selection.selected.contains("Key1"));
    }

    #[test]
    fn bulk_selection_only_changes_matching_fields() {
        let fields = ["key1", "key2", "other"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let mut selection = FieldSelection::new(fields, BTreeSet::from(["other".to_string()]));
        selection.filter("key");
        selection.set_visible_checked(true);
        assert_eq!(selection.selected.len(), 3);
        selection.filter("key1");
        selection.set_visible_checked(false);
        assert_eq!(
            selection.selected,
            BTreeSet::from(["key2".to_string(), "other".to_string()])
        );
        selection.filter("missing");
        selection.set_visible_checked(false);
        assert_eq!(selection.selected.len(), 2);
        selection.filter("");
        assert_eq!(selection.visible.len(), 3);
    }

    #[test]
    fn old_exemptions_stay_available_after_source_reload() {
        let selection = FieldSelection::new(
            BTreeSet::from(["new".to_string()]),
            BTreeSet::from(["old".to_string()]),
        );
        assert_eq!(selection.fields, vec!["new", "old"]);
        assert!(selection.selected.contains("old"));
    }
}
