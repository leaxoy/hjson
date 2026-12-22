use crate::json_model::{FlatNode, JsonTree, JsonType};

use std::{collections::HashSet, ops::Range};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub node_id: usize,
    pub depth: usize,
    pub expanded: bool,
}

pub fn tree_list_splice<T: Eq>(old: &[T], new: &[T]) -> (Range<usize>, usize) {
    let prefix = old
        .iter()
        .zip(new)
        .take_while(|(old, new)| old == new)
        .count();
    let max_suffix = old.len().min(new.len()).saturating_sub(prefix);
    let suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(max_suffix)
        .take_while(|(old, new)| old == new)
        .count();
    (prefix..old.len() - suffix, new.len() - prefix - suffix)
}

fn tree_child_ids(doc: &JsonTree, id: usize, sort_keys: bool) -> Vec<usize> {
    let node = &doc.nodes[id];
    let mut children = node.children.clone();
    if sort_keys && node.typ == JsonType::Object {
        children.sort_by(|a, b| doc.nodes[*a].key.cmp(&doc.nodes[*b].key));
    }
    children
}

fn node_matches(node: &FlatNode, q: &str) -> bool {
    node.key
        .as_deref()
        .is_some_and(|key| contains_folded(key, q))
        || contains_folded(&node.summary, q)
}

fn contains_folded(text: &str, lowercase_query: &str) -> bool {
    if text.is_ascii() && lowercase_query.is_ascii() {
        return text
            .as_bytes()
            .windows(lowercase_query.len())
            .any(|window| window.eq_ignore_ascii_case(lowercase_query.as_bytes()));
    }
    text.to_lowercase().contains(lowercase_query)
}

pub fn build_tree_rows(
    doc: &JsonTree,
    query: Option<&str>,
    expanded: &HashSet<usize>,
    sort_keys: bool,
) -> (Vec<TreeRow>, usize) {
    if doc.nodes.is_empty() {
        return (Vec::new(), 0);
    }

    let (included, hits) = if let Some(query) = query {
        let matched = doc
            .nodes
            .iter()
            .map(|node| node_matches(node, query))
            .collect::<Vec<_>>();
        let hits = matched.iter().filter(|&&matched| matched).count();
        let mut included = matched;
        for id in (1..doc.nodes.len()).rev() {
            if included[id]
                && let Some(parent) = doc.nodes[id].parent
            {
                included[parent] = true;
            }
        }
        (Some(included), hits)
    } else {
        (None, 0)
    };

    if included.as_ref().is_some_and(|included| !included[0]) {
        return (Vec::new(), 0);
    }

    let filtered = included.is_some();
    let mut rows = Vec::new();
    let mut stack = vec![(0, 0)];
    while let Some((node_id, depth)) = stack.pop() {
        if included.as_ref().is_some_and(|included| !included[node_id]) {
            continue;
        }
        let node = &doc.nodes[node_id];
        let is_expanded = !node.children.is_empty() && (filtered || expanded.contains(&node_id));
        rows.push(TreeRow {
            node_id,
            depth,
            expanded: is_expanded,
        });
        if is_expanded {
            let children = tree_child_ids(doc, node_id, sort_keys);
            stack.extend(children.into_iter().rev().map(|child| (child, depth + 1)));
        }
    }
    (rows, hits)
}

/// Adapts the existing JSON filter/order policy to NSH's hierarchical Tree items.
/// Expansion is deliberately left to Tree, not baked into its item model.
pub fn build_tree_items(
    doc: &JsonTree,
    query: Option<&str>,
    sort_keys: bool,
) -> (Vec<nsh_base::TreeItem>, usize) {
    let containers = doc
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(id, n)| (!n.children.is_empty()).then_some(id))
        .collect();
    let (rows, hits) = build_tree_rows(doc, query, &containers, sort_keys);
    let mut children: Vec<Vec<nsh_base::TreeItem>> = vec![Vec::new(); doc.nodes.len()];
    let mut roots = Vec::new();
    for row in rows.into_iter().rev() {
        let node = &doc.nodes[row.node_id];
        let key = node
            .key
            .clone()
            .or_else(|| node.index.map(|i| format!("[{i}]")))
            .unwrap_or("$".into());
        let item =
            nsh_base::TreeItem::new(row.node_id.to_string(), format!("{key}: {}", node.summary))
                .expandable(!node.children.is_empty())
                .children(std::mem::take(&mut children[row.node_id]).into_iter().rev());
        if let Some(parent) = node.parent {
            children[parent].push(item);
        } else {
            roots.push(item);
        }
    }
    roots.reverse();
    (roots, hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nsh_tree_items_keep_hierarchy_order_and_stable_ids() {
        let doc = JsonTree::parse(r#"{"z":0,"items":[{"b":2,"a":1},3],"a":1}"#).unwrap();
        let (items, hits) = build_tree_items(&doc, None, true);
        assert_eq!(hits, 0);
        assert_eq!(items[0].id, "0");
        let children = &items[0].children;
        assert!(children[0].label.starts_with("a:"));
        assert!(children[1].label.starts_with("items:"));
        assert!(children[2].label.starts_with("z:"));
        let array = &children[1].children;
        assert!(array[0].label.starts_with("[0]:"));
        assert!(array[1].label.starts_with("[1]:"));
        assert!(array[0].children[0].label.starts_with("a:"));
        let id = array[0].children[0].id.parse::<usize>().unwrap();
        assert_eq!(doc.json_path(id), "$.items[0].a");
        let (unsorted, _) = build_tree_items(&doc, None, false);
        assert!(unsorted[0].children[0].label.starts_with("z:"));
    }

    #[test]
    fn nsh_tree_filter_keeps_ancestors_and_handles_no_matches() {
        let doc = JsonTree::parse(r#"{"nested":{"target":42,"other":1},"unrelated":2}"#).unwrap();
        let (items, hits) = build_tree_items(&doc, Some("TARGET".to_lowercase().as_str()), true);
        assert_eq!(hits, 1);
        assert_eq!(items[0].children.len(), 1);
        assert!(items[0].children[0].label.starts_with("nested:"));
        assert_eq!(items[0].children[0].children.len(), 1);
        assert!(
            items[0].children[0].children[0]
                .label
                .starts_with("target:")
        );
        assert!(build_tree_items(&doc, Some("missing"), true).0.is_empty());
        for text in ["null", "{}", "[]", "42"] {
            let doc = JsonTree::parse(text).unwrap();
            let (items, _) = build_tree_items(&doc, None, true);
            assert_eq!(items.len(), 1);
            assert!(items[0].children.is_empty());
        }
    }

    fn all_containers(doc: &JsonTree) -> HashSet<usize> {
        doc.nodes
            .iter()
            .enumerate()
            .filter_map(|(id, node)| (!node.children.is_empty()).then_some(id))
            .collect()
    }

    #[test]
    fn tree_sorts_object_keys_and_preserves_array_indices() {
        let doc = JsonTree::parse(r#"{"z":0,"items":[{"b":2,"a":1},3],"a":1}"#).unwrap();
        let (rows, _) = build_tree_rows(&doc, None, &all_containers(&doc), true);

        let root_keys = rows
            .iter()
            .map(|row| &doc.nodes[row.node_id])
            .filter(|node| node.parent == Some(0))
            .map(|node| node.key.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(root_keys, ["a", "items", "z"]);

        let array_id = doc
            .nodes
            .iter()
            .position(|node| node.key.as_deref() == Some("items"))
            .unwrap();
        let indices = rows
            .iter()
            .map(|row| &doc.nodes[row.node_id])
            .filter(|node| node.parent == Some(array_id))
            .map(|node| node.index.unwrap())
            .collect::<Vec<_>>();
        assert_eq!(indices, [0, 1]);

        let nested_id = doc.nodes[array_id].children[0];
        let nested_keys = rows
            .iter()
            .map(|row| &doc.nodes[row.node_id])
            .filter(|node| node.parent == Some(nested_id))
            .map(|node| node.key.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(nested_keys, ["a", "b"]);
    }

    #[test]
    fn tree_preserves_object_order_when_sorting_is_disabled() {
        let doc = JsonTree::parse(r#"{"z":0,"a":1}"#).unwrap();
        let (rows, _) = build_tree_rows(&doc, None, &all_containers(&doc), false);
        let root_keys = rows
            .iter()
            .map(|row| &doc.nodes[row.node_id])
            .filter(|node| node.parent == Some(0))
            .map(|node| node.key.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(root_keys, ["z", "a"]);
    }

    #[test]
    fn collapsed_tree_keeps_root_and_first_level_visible() {
        let doc = JsonTree::parse(r#"{"a":1,"nested":{"b":2}}"#).unwrap();
        let expanded = HashSet::from([0]);
        let (rows, _) = build_tree_rows(&doc, None, &expanded, true);
        let ids = rows.iter().map(|row| row.node_id).collect::<Vec<_>>();
        assert_eq!(ids, [0, 1, 2]);
    }

    #[test]
    fn tree_filter_keeps_matching_ancestors() {
        let doc = JsonTree::parse(r#"{"a":1,"nested":{"target":"value","other":2}}"#).unwrap();
        let expanded = HashSet::from([0]);
        let (rows, hits) = build_tree_rows(&doc, Some("target"), &expanded, true);
        let keys = rows
            .iter()
            .filter_map(|row| doc.nodes[row.node_id].key.as_deref())
            .collect::<Vec<_>>();
        assert_eq!(hits, 1);
        assert_eq!(keys, ["nested", "target"]);
    }

    #[test]
    fn tree_list_splice_only_replaces_changed_rows() {
        assert_eq!(tree_list_splice(&[0, 1, 2], &[0, 1, 3, 4, 2]), (2..2, 2));
        assert_eq!(tree_list_splice(&[0, 1, 3, 4, 2], &[0, 1, 2]), (2..4, 0));
        assert_eq!(tree_list_splice(&[0, 1, 2], &[0, 2, 1]), (1..3, 2));
    }
}
