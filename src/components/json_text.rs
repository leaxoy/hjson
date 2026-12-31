//! Shared NSH editor configuration and UTF-16 decoration adapters.
//!
//! This is a typed builder adapter, not a separate component: callers keep
//! EditorElement's ref, decorations, focus and change APIs.
use crate::views::settings;
use nsh_base::{
    Editor, EditorChange, EditorDecoration, EditorElement, EditorPosition, EditorRange,
};

use nsh_core::prelude::*;

pub fn editor(value: Signal<String>, reference: &ComponentRef<Editor>) -> EditorElement {
    let s = settings::settings();
    nsh_base::editor()
        .component_ref(reference)
        .value(move || SharedString::from(value.get()))
        .on_change(move |change: &EditorChange| {
            value.set(change.value.to_string());
        })
        .language("json")
        .highlighting(false)
        .decorations(move || syntax_decorations(&value.get()))
        .tab_size(Some(2))
        .indent_guides(true)
        .classes(move || {
            let mut classes = nsh_base::EditorClasses::default();
            classes.gutter = Some("bg-transparent".into());
            classes.line_number = Some("text-[#777777] dark:text-[#999999]".into());
            classes.active_line_number = Some("text-[#171717] dark:text-[#eeeeee]".into());
            classes.active_line = Some("bg-[#f5f5f5] dark:bg-[#303236]".into());
            classes.indent_guide = Some("bg-[#e7e7e7] dark:bg-[#393b3f]".into());
            classes.content = Some("bg-transparent".into());
            classes
        })
        .line_numbers(move || s.with(|s| s.line_numbers))
        .soft_wrap(move || s.with(|s| s.wrap_raw_lines))
        .font_family(move || SharedString::from(s.with(|s| s.mono_family())))
        .font_size(move || px(s.with(|s| s.json_font())))
        .line_height(move || px(s.with(|s| s.row_height())))
        .scroll_beyond_last_line(false)
        .flex_1()
        .min_h_0()
}

pub fn line_range(text: &str, line: usize) -> EditorRange {
    let column = text
        .lines()
        .nth(line)
        .map_or(0, |s| s.encode_utf16().count()) as u32;
    EditorRange::new(
        EditorPosition::new(line as u32, 0),
        EditorPosition::new(line as u32, column),
    )
}

pub fn syntax_decorations(text: &str) -> Vec<EditorDecoration> {
    let colors = crate::syntax::active();
    crate::syntax::highlight(text)
        .iter()
        .enumerate()
        .flat_map(|(line, spans)| {
            let mut column = 0;
            spans.iter().map(move |span| {
                let start = column;
                column += span.text.encode_utf16().count() as u32;
                let color = match span.kind {
                    crate::syntax::SpanKind::Key => colors.key,
                    crate::syntax::SpanKind::Str => colors.string,
                    crate::syntax::SpanKind::Num => colors.number,
                    crate::syntax::SpanKind::Bool => colors.bool_kw,
                    crate::syntax::SpanKind::Null => colors.null,
                    _ => colors.punct,
                };
                let mut d = EditorDecoration::default();
                d.range = EditorRange::new(
                    EditorPosition::new(line as u32, start),
                    EditorPosition::new(line as u32, column),
                );
                d.style = Some(nsh_core::element::Style::default().with(
                    nsh_core::StyleKey::Color,
                    nsh_core::PropertyValue::Color(Some(color.into())),
                ));
                d
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoration_columns_are_utf16() {
        let r = line_range("  \"emoji\": \"😀\"", 0);
        assert_eq!(r.end.column, 15);
    }
}
