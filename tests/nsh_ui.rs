use nsh_engine::{EngineConfig, Root};

use nsh_testing::Headless;
use nsh_testing::{StubNetwork, StubResponse};

use std::{sync::Arc, time::Duration};

fn app() -> Headless {
    app_with_network(None)
}

fn app_with_network(network: Option<Arc<dyn nsh_engine::Network>>) -> Headless {
    let root = Root::of::<hjson::App>()
        .translations(hjson::i18n::translations())
        .url_schemes(["file"])
        .app_info_json(include_str!("../nsh.json"));
    let mut config = EngineConfig::new(root);
    config.network = network;
    config.viewport =
        nsh_core::geometry::size(nsh_core::geometry::px(1280.), nsh_core::geometry::px(860.));
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    Headless::start(config).unwrap()
}

#[test]
fn native_document_tabs_navigate_and_close_without_losing_document() {
    let mut app = tree_test_app(r#"{"keep":42}"#);
    assert_eq!(app.screen().count("role:tablist[Documents]").unwrap(), 1);
    app.press("id:new-tab").unwrap();
    app.press("id:new-tab").unwrap();
    assert_eq!(app.screen().count("role:tab").unwrap(), 3);
    app.press("id:document-tab-2").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-2"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press_key("right").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-3"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press_key("end").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-4"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press_key("right").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-2"))
            .unwrap()
            .unwrap()
            .selected
    );
    // Closing an inactive tab must not activate or destroy the current one.
    app.press("id:document-tab-close-3").unwrap();
    assert_eq!(app.screen().count("role:tab").unwrap(), 2);
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-2"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press("id:doc-copy").unwrap();
    assert_eq!(app.screen().clipboard(), Some("{\n  \"keep\": 42\n}"));
    app.right_click("id:document-tab-2").unwrap();
    let label = app
        .menu()
        .unwrap()
        .into_iter()
        .find(|i| i.label == "Rename tab" || i.label == "重命名标签页")
        .unwrap()
        .label;
    app.choose_menu_item(&label).unwrap();
    app.wait_for_within("id:rename-input", Duration::from_secs(3))
        .unwrap();
    app.clear("id:rename-input").unwrap();
    app.type_text("id:rename-input", "Kept JSON").unwrap();
    app.press("text:/^(Apply|应用)$/").unwrap();
    app.wait_for_within("role:tab[Kept JSON]", Duration::from_secs(3))
        .unwrap();
    app.right_click("id:document-tab-4").unwrap();
    app.choose_menu_item("Move before Kept JSON").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-2"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press("id:document-tab-4").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:document-tab-2"))
            .unwrap()
            .unwrap()
            .selected
    );
}

#[test]
fn native_settings_tabs_and_toolbar_toggles_report_their_states() {
    let mut app = tree_test_app(r#"{"a":1}"#);
    assert_eq!(
        app.screen()
            .accessibility(Some("id:raw-toolbar"))
            .unwrap()
            .unwrap()
            .role,
        Some(nsh_core::AccessibilityRole::Toolbar)
    );
    app.press("id:doc-edit").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:doc-edit"))
            .unwrap()
            .unwrap()
            .pressed,
        Some(nsh_core::Checked::True)
    );
    app.press("id:doc-edit").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:doc-edit"))
            .unwrap()
            .unwrap()
            .pressed,
        Some(nsh_core::Checked::False)
    );
    app.press("id:pane-mode-1").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:pane-mode-1"))
            .unwrap()
            .unwrap()
            .pressed,
        Some(nsh_core::Checked::True)
    );
    app.press("id:pane-mode-0").unwrap();
    app.press("id:settings-button").unwrap();
    app.wait_for_within("id:settings-sections", Duration::from_secs(3))
        .unwrap();
    app.press("id:settings-section-0").unwrap();
    app.type_text("role:spinbutton", "").unwrap();
    // Language, appearance, glass switch, then the vertical tabs.
    for _ in 0..4 {
        app.press_key("shift+tab").unwrap();
    }
    app.press_key("down").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:settings-section-1"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press_key("end").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:settings-section-2"))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press_key("home").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:settings-section-0"))
            .unwrap()
            .unwrap()
            .selected
    );
    assert_eq!(app.screen().count("role:spinbutton").unwrap(), 1);
    app.press_key("escape").unwrap();
    assert_eq!(app.window_ids().unwrap(), ["main"]);
}

#[test]
fn code_font_is_a_dropdown_that_defaults_to_the_system_monospace_font() {
    let mut app = app();
    app.wait_for_within("id:home-page", Duration::from_secs(3))
        .unwrap();
    app.press("id:settings-button").unwrap();
    app.wait_for_within("id:settings-sections", Duration::from_secs(3))
        .unwrap();
    app.press("id:settings-section-1").unwrap();
    app.wait_for_within("id:settings-font-trigger", Duration::from_secs(3))
        .unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:settings-font-trigger"))
            .unwrap()
            .unwrap()
            .expanded
            == Some(false)
    );
    app.press("id:settings-font-trigger").unwrap();
    app.wait_for_within(
        "role:option[Follow system (monospace)]",
        Duration::from_secs(3),
    )
    .unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:settings-font-trigger"))
            .unwrap()
            .unwrap()
            .expanded
            == Some(true)
    );
    app.press("role:option[Follow system (monospace)]").unwrap();
    app.wait_for_within("text:Follow system (monospace)", Duration::from_secs(3))
        .unwrap();
    assert!(
        app.screen()
            .accessibility(Some("id:settings-font-trigger"))
            .unwrap()
            .unwrap()
            .expanded
            == Some(false)
    );
}

#[test]
#[cfg(target_os = "macos")]
fn history_header_reserves_macos_window_controls_only_at_window_edge() {
    use nsh_core::geometry::{px, size};
    let mut app = app();
    app.wait_for_within("id:home-page", Duration::from_secs(3))
        .unwrap();
    for width in [1280., 900.] {
        app.set_viewport(size(px(width), px(600.))).unwrap();
        let closed = app.screen().layout("id:toggle-history").unwrap().unwrap();
        assert!((closed.bounds.origin.x.0 - 78.).abs() < 0.1);
        app.press("id:toggle-history").unwrap();
        app.wait_for_within("id:history-title", Duration::from_secs(3))
            .unwrap();
        let title = app.screen().layout("id:history-title").unwrap().unwrap();
        let header = app.screen().layout("id:history-toolbar").unwrap().unwrap();
        let tabs = app.screen().layout("id:tab-bar").unwrap().unwrap();
        let toggle = app.screen().layout("id:toggle-history").unwrap().unwrap();
        assert!(!title.hidden && !title.clipped);
        assert!(
            title.bounds.origin.x.0 >= 78.,
            "title overlaps traffic lights: {title:?}"
        );
        assert!((header.bounds.size.height.0 - 36.).abs() < 0.1);
        assert!((header.bounds.origin.y.0 - tabs.bounds.origin.y.0).abs() < 0.1);
        assert!(
            (toggle.bounds.origin.x.0 - tabs.bounds.origin.x.0 - 8.).abs() < 0.1,
            "duplicate inset: {toggle:?} / {tabs:?}"
        );
        app.press("id:toggle-history").unwrap();
        assert!(app.screen().layout("id:history-panel").unwrap().is_none());
        let closed = app.screen().layout("id:toggle-history").unwrap().unwrap();
        assert!((closed.bounds.origin.x.0 - 78.).abs() < 0.1);
    }
}

#[test]
fn home_action_contents_are_vertically_centered() {
    use nsh_core::geometry::{px, size};
    let mut app = app();
    app.wait_for_within("id:home-page", Duration::from_secs(3))
        .unwrap();
    for viewport in [(1280., 860.), (900., 600.)] {
        app.set_viewport(size(px(viewport.0), px(viewport.1)))
            .unwrap();
        for icon in ["clipboard", "globe", "file-braces", "pencil", "braces"] {
            let row = app
                .screen()
                .layout(&format!("id:home-action-{icon}"))
                .unwrap()
                .unwrap();
            let content = app
                .screen()
                .layout(&format!("id:home-action-content-{icon}"))
                .unwrap()
                .unwrap();
            assert!(!row.hidden && !row.clipped && !content.hidden && !content.clipped);
            assert!((row.bounds.size.height.0 - 44.).abs() < 0.1);
            let row_center = row.bounds.origin.y.0 + row.bounds.size.height.0 / 2.;
            let content_center = content.bounds.origin.y.0 + content.bounds.size.height.0 / 2.;
            assert!(
                (row_center - content_center).abs() < 0.1,
                "{icon}: row={row:?}, content={content:?}"
            );
        }
    }
}

#[test]
fn document_divider_is_visible_and_keeps_native_resize_handle() {
    use nsh_core::geometry::{point, px};
    let mut app = tree_test_app(r#"{"a":1,"nested":{"b":2}}"#);
    app.wait_for_within("role:splitter[Raw / Tree]", Duration::from_secs(3))
        .unwrap();
    let handle = app
        .screen()
        .layout("role:splitter[Raw / Tree]")
        .unwrap()
        .unwrap();
    assert!(
        (handle.bounds.size.width.0 - 9.).abs() < 0.1,
        "drag area must remain wider than the line"
    );
    let nodes = app.screen().layout_nodes();
    let divider = nodes
        .iter()
        .find(|n| {
            (n.bounds.size.width.0 - 1.).abs() < 0.1
                && (n.bounds.size.height.0 - handle.bounds.size.height.0).abs() < 0.1
                && n.bounds.size.height.0 > 500.
        })
        .expect("full-height 1px divider");
    let selector = format!("view:{}", divider.id);
    let style = app.screen().view_style(&selector).unwrap().unwrap();
    assert!(
        matches!(style.background_color, Some(0xd0d0d0ff | 0x50545aff)),
        "{style:?}"
    );
    app.hover("role:splitter[Raw / Tree]").unwrap();
    assert_eq!(
        app.screen()
            .view_style(&selector)
            .unwrap()
            .unwrap()
            .background_color,
        Some(0x4c8bf5ff)
    );
    let before = app
        .screen()
        .layout("id:raw-toolbar")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    app.drag(
        "role:splitter[Raw / Tree]",
        point(px(100.), px(0.)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    let after = app
        .screen()
        .layout("id:raw-toolbar")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    assert!((after - before - 100.).abs() < 2., "{before} -> {after}");
    for pane in [1, 2, 0] {
        app.press(&format!("id:pane-mode-{pane}")).unwrap();
        assert_eq!(
            app.screen().count("role:splitter[Raw / Tree]").unwrap(),
            usize::from(pane == 0)
        );
    }
}

#[test]
fn compact_workbench_fits_default_and_minimum_window_sizes() {
    use nsh_core::geometry::{px, size};
    let mut app = app();
    app.wait_for_within("text:/^(Paste JSON|粘贴 JSON)$/", Duration::from_secs(3))
        .unwrap();
    app.set_clipboard(Some(
        r#"{"long_property_name":{"items":[1,2,3]},"decoded":"{\"nested\":true}"}"#.into(),
    ));
    app.press("text:/^(Paste JSON|粘贴 JSON)$/").unwrap();
    app.wait_for_within("id:doc-editor", Duration::from_secs(3))
        .unwrap();
    for width in [1280., 900.] {
        app.set_viewport(size(px(width), px(600.))).unwrap();
        for (selector, height) in [
            ("id:tab-bar", 36.),
            ("id:raw-toolbar", 32.),
            ("id:tree-toolbar", 32.),
            ("id:doc-status", 28.),
        ] {
            let layout = app.screen().layout(selector).unwrap().unwrap();
            assert!(!layout.hidden && !layout.clipped, "{selector}: {layout:?}");
            assert!(
                (layout.bounds.size.height.0 - height).abs() < 0.1,
                "{selector}: {layout:?}"
            );
        }
        let raw = app
            .screen()
            .layout("id:raw-toolbar")
            .unwrap()
            .unwrap()
            .bounds;
        let tree = app
            .screen()
            .layout("id:tree-toolbar")
            .unwrap()
            .unwrap()
            .bounds;
        assert!(
            (raw.size.width.0 - tree.size.width.0).abs() < 3.,
            "uneven panes: {raw:?} / {tree:?}"
        );
        for selector in [
            "id:doc-reload",
            "id:doc-edit",
            "id:doc-line-numbers",
            "id:doc-compare",
            "id:doc-copy",
            "id:doc-export",
            "id:tree-search",
            "id:tree-expand",
            "id:tree-collapse",
            "id:pane-mode-0",
            "id:pane-mode-1",
            "id:pane-mode-2",
        ] {
            let layout = app.screen().layout(selector).unwrap().unwrap();
            assert!(
                !layout.hidden && !layout.clipped,
                "{width}: {selector}: {layout:?}"
            );
            assert!(
                layout.bounds.origin.x.0 >= 0.
                    && layout.bounds.origin.x.0 + layout.bounds.size.width.0 <= width + 0.1,
                "{width}: {selector}: {layout:?}"
            );
        }
    }
    for pane in [1, 2, 0] {
        app.press(&format!("id:pane-mode-{pane}")).unwrap();
        let raw = app.screen().layout("id:raw-toolbar").unwrap();
        let tree = app.screen().layout("id:tree-toolbar").unwrap();
        assert_eq!(raw.is_some_and(|l| !l.hidden), pane != 2);
        assert_eq!(tree.is_some_and(|l| !l.hidden), pane != 1);
    }
}

fn network_response(status: u16, body: &str) -> StubResponse {
    let mut response = StubResponse::default();
    response.status = status;
    response.headers = vec![("Content-Type".into(), "application/json".into())];
    response.body = body.as_bytes().to_vec();
    response
}

fn open_url_input(app: &mut Headless, url: &str) {
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    app.press_key("mod+l").unwrap();
    app.wait_for_within("id:url-input", Duration::from_secs(3))
        .unwrap();
    app.type_text("id:url-input", url).unwrap();
}

#[test]
fn url_import_uses_nsh_fetch_and_retains_title_and_reload() {
    let url = "https://api.example.com/data.json";
    let network = Arc::new(StubNetwork::new([(
        url.into(),
        network_response(200, r#"{"remote":"你好😀","value":42}"#),
    )]));
    let mut app = app_with_network(Some(network.clone()));
    open_url_input(&mut app, &format!("  {url}  "));
    app.type_text("id:import-title", "Remote JSON").unwrap();
    app.press("text:/^(Open|打开)$/").unwrap();
    app.wait_for_within("id:doc-editor", Duration::from_secs(3))
        .unwrap();
    app.wait_for_within("text:Remote JSON", Duration::from_secs(3))
        .unwrap();
    assert_eq!(app.window_ids().unwrap(), ["main"]);
    app.press("id:doc-copy").unwrap();
    let value: serde_json::Value = serde_json::from_str(app.screen().clipboard().unwrap()).unwrap();
    assert_eq!(value["remote"], "你好😀");
    assert_eq!(value["value"], 42);
    let requests = network.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].url, url);
    // NSH 0.12's engine follows redirects itself (re-checking access per hop),
    // so the hop it hands to the network stack must not follow them again.
    assert!(!requests[0].follow_redirects);
    app.press("id:doc-reload").unwrap();
    let label = app
        .menu()
        .unwrap()
        .into_iter()
        .find(|e| e.label == "Reload" || e.label == "重新载入")
        .unwrap()
        .label;
    app.choose_menu_item(&label).unwrap();
    app.wait_for_within("text:data.json", Duration::from_secs(3))
        .unwrap();
    assert_eq!(network.requests().len(), 2);
}

#[test]
fn url_import_reports_http_network_and_json_errors() {
    for (name, response, expected) in [
        (
            "status",
            network_response(404, r#"{"error":"missing"}"#),
            "HTTP 404",
        ),
        (
            "offline",
            {
                let mut r = network_response(200, "");
                r.error = Some("offline-test".into());
                r
            },
            "offline-test",
        ),
        (
            "invalid",
            network_response(200, "not json"),
            "text:/^(Parse failed:|解析失败：)/",
        ),
    ] {
        let url = format!("https://api.example.com/{name}.json");
        let network = Arc::new(StubNetwork::new([(url.clone(), response)]));
        let mut app = app_with_network(Some(network.clone()));
        open_url_input(&mut app, &url);
        app.press("text:/^(Open|打开)$/").unwrap();
        let selector = if expected.starts_with("text:") {
            expected.to_owned()
        } else {
            format!("text:/{expected}/")
        };
        app.wait_for_within(&selector, Duration::from_secs(3))
            .unwrap();
        assert_eq!(network.requests().len(), 1);
        assert!(
            !app.screen()
                .texts()
                .iter()
                .any(|t| *t == "Raw" || *t == "原文")
        );
    }
}

#[test]
fn url_import_rejects_empty_url_before_fetch() {
    let network = Arc::new(StubNetwork::default());
    let mut app = app_with_network(Some(network.clone()));
    open_url_input(&mut app, "   ");
    app.press("text:/^(Open|打开)$/").unwrap();
    app.wait_for_within("text:/(Enter a URL|请输入 URL)/", Duration::from_secs(3))
        .unwrap();
    assert!(network.requests().is_empty());
}

#[test]
fn manual_import_closes_input_window_without_canceling_load() {
    let mut app = app();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    app.press_key("mod+i").unwrap();
    app.wait_for_within("id:manual-editor", Duration::from_secs(3))
        .unwrap();
    app.type_text("id:manual-editor", r#"{"manual":true}"#)
        .unwrap();
    app.press("text:/^(Open|打开)$/").unwrap();
    app.wait_for_within("id:doc-editor", Duration::from_secs(3))
        .unwrap();
    assert_eq!(app.window_ids().unwrap(), ["main"]);
    app.press("id:doc-copy").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap()["manual"],
        true
    );
}

#[test]
fn file_picker_and_export_round_trip() {
    let mut app = app();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    let source = std::env::temp_dir().join(format!("hjson-picker-{}.json", std::process::id()));
    let output = std::env::temp_dir().join(format!("hjson-export-{}.json", std::process::id()));
    std::fs::write(&source, r#"{"exported":42}"#).unwrap();
    app.on_open_dialog(vec![source.clone()]).unwrap();
    app.press_key("mod+o").unwrap();
    app.wait_for_within("id:doc-editor", Duration::from_secs(3))
        .unwrap();
    app.on_save_dialog(Some(output.clone())).unwrap();
    app.press("id:doc-export").unwrap();
    let label = app.menu().unwrap()[0].label.clone();
    app.choose_menu_item(&label).unwrap();
    app.wait(Duration::from_millis(100)).unwrap();
    let actual = std::fs::read_to_string(&output);
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(output).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&actual.unwrap()).unwrap()["exported"],
        42
    );
}

#[test]
fn native_file_event_opens_json() {
    let mut app = app();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    let path = std::env::temp_dir().join(format!("hjson-nsh-event-{}.json", std::process::id()));
    std::fs::write(&path, "{\"native_event\":true}").unwrap();
    let url = url::Url::from_file_path(&path).unwrap();
    app.open_with_url(url.as_str()).unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.press_window_close("main").unwrap();
    assert!(
        !app.quit(),
        "macOS keeps the application alive without a window"
    );
    app.open_with_url(url.as_str()).unwrap();
    let outcome = app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3));
    std::fs::remove_file(&path).unwrap();
    outcome.unwrap();
}

#[test]
fn editing_is_literal_until_locked_and_pending_work_survives_tab_switch() {
    let mut app = app();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    app.press("text:/^(Sample document|示例文档)$/").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.press("id:doc-edit").unwrap();
    app.clear("id:doc-editor").unwrap();
    app.type_text(
        "id:doc-editor",
        r#"{"edited":42,"payload":"{\"nested\":true}"}"#,
    )
    .unwrap();
    app.press_key("mod+t").unwrap();
    app.wait(Duration::from_millis(250)).unwrap();
    app.press_key("mod+1").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    assert!(app.screen().texts().contains(&"42"));
    app.press("id:doc-edit").unwrap();
    app.press("id:doc-copy").unwrap();
    let clipboard = app.screen().clipboard().unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(clipboard).unwrap()["payload"]["nested"],
        true
    );
}

#[test]
fn fields_can_be_ignored_without_changing_original_json() {
    let mut app = app();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    app.press_key("mod+d").unwrap();
    app.type_text("id:diff-editor-0", r#"{"noise":1,"keep":true}"#)
        .unwrap();
    app.type_text("id:diff-editor-1", r#"{"noise":2,"keep":true}"#)
        .unwrap();
    app.press("text:/^(Compare|对比)$/").unwrap();
    app.wait_for_within("text:1 changes · 0 ignored fields", Duration::from_secs(3))
        .unwrap();
    app.press("text:/^(Ignore fields…|豁免字段…)$/").unwrap();
    app.wait_for_within("text:noise", Duration::from_secs(3))
        .unwrap();
    app.press("text:noise").unwrap();
    app.press("text:/^(Apply|应用)$/").unwrap();
    app.wait_for_within("text:0 changes · 1 ignored fields", Duration::from_secs(3))
        .unwrap();
    assert!(app.screen().texts().iter().any(|s| s.contains("noise")));
}

fn tree_test_app(json: &str) -> Headless {
    let mut app = app();
    app.wait_for_within("text:/^(Paste JSON|粘贴 JSON)$/", Duration::from_secs(3))
        .unwrap();
    app.set_clipboard(Some(json.into()));
    app.press("text:/^(Paste JSON|粘贴 JSON)$/").unwrap();
    app.wait_for_within("role:tree", Duration::from_secs(3))
        .unwrap();
    app
}

#[test]
fn official_tree_preserves_filter_expansion_selection_and_native_semantics() {
    let mut app = tree_test_app(r#"{"a":{"child":1},"b":2}"#);
    let folder = "role:treeitem[/^a:/]";
    let child = "role:treeitem[/^child:/]";
    let node = app.screen().accessibility(Some(folder)).unwrap().unwrap();
    assert_eq!(node.expanded, Some(false));
    assert_eq!(node.level, Some(2));
    app.type_text("id:tree-search", "CHILD").unwrap();
    app.wait_for_within(child, Duration::from_secs(3)).unwrap();
    assert_eq!(app.screen().count("role:treeitem").unwrap(), 3);
    assert_eq!(
        app.screen()
            .accessibility(Some(child))
            .unwrap()
            .unwrap()
            .level,
        Some(3)
    );
    app.clear("id:tree-search").unwrap();
    assert_eq!(
        app.screen().count(child).unwrap(),
        0,
        "filter must not expand saved state"
    );
    app.press(folder).unwrap();
    app.wait_for_within(child, Duration::from_secs(3)).unwrap();
    let node = app.screen().accessibility(Some(folder)).unwrap().unwrap();
    assert!(node.selected);
    assert_eq!(node.expanded, Some(true));
    app.press_key("right").unwrap();
    assert!(
        app.screen()
            .accessibility(Some(child))
            .unwrap()
            .unwrap()
            .selected
    );
    app.wait_for_within("text:$.a.child", Duration::from_secs(3))
        .unwrap();
    app.press_key("left").unwrap();
    assert!(
        app.screen()
            .accessibility(Some(folder))
            .unwrap()
            .unwrap()
            .selected
    );
    app.press_key("left").unwrap();
    assert_eq!(app.screen().count(child).unwrap(), 0);
    app.press("id:tree-expand").unwrap();
    assert_eq!(app.screen().count(child).unwrap(), 1);
    app.press("id:tree-collapse").unwrap();
    assert_eq!(app.screen().count(child).unwrap(), 0);
    app.type_text("id:tree-search", "no-such-node").unwrap();
    assert_eq!(app.screen().count("role:treeitem").unwrap(), 0);
    app.clear("id:tree-search").unwrap();
    assert_eq!(app.screen().count(folder).unwrap(), 1);
}

#[test]
fn official_tree_keeps_context_copy_paths_and_open_subtree() {
    let mut app = tree_test_app(r#"{"a":{"child":1},"b":2}"#);
    app.press("role:treeitem[/^a:/]").unwrap();
    app.right_click("id:tree-node-2").unwrap();
    let items = app.menu().unwrap();
    assert!(items.iter().any(|i| i.label == "JSONPath"));
    assert!(items.iter().any(|i| i.label == "JSON Pointer"));
    assert!(items.iter().any(|i| i.label == "jq"));
    app.choose_menu_item("JSONPath").unwrap();
    assert_eq!(app.screen().clipboard(), Some("$.a.child"));
    app.right_click("id:tree-node-2").unwrap();
    let label = app
        .menu()
        .unwrap()
        .into_iter()
        .find(|i| i.label == "Copy value" || i.label == "复制 Value")
        .unwrap()
        .label;
    app.choose_menu_item(&label).unwrap();
    assert_eq!(app.screen().clipboard(), Some("1"));
    app.right_click("id:tree-node-1").unwrap();
    let label = app
        .menu()
        .unwrap()
        .into_iter()
        .find(|i| i.label == "Open node in new tab" || i.label == "在新标签页打开该节点")
        .unwrap()
        .label;
    app.choose_menu_item(&label).unwrap();
    app.wait_for_within("text:$.a", Duration::from_secs(3))
        .unwrap();
    app.press("id:doc-copy").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap(),
        serde_json::json!({"child":1})
    );
}

#[test]
fn official_tree_virtualizes_large_json_and_scrolls_keyboard_selection() {
    let json = serde_json::to_string(&(0..2000).collect::<Vec<_>>()).unwrap();
    let mut app = tree_test_app(&json);
    assert!(
        app.screen().count("role:treeitem").unwrap() < 100,
        "must only mount visible tree rows"
    );
    app.press("role:treeitem[/^\\$:/]").unwrap();
    app.press_key("right").unwrap();
    app.press_key("end").unwrap();
    app.wait_for_within("text:$[1999]", Duration::from_secs(3))
        .unwrap();
    app.wait_for_within("role:treeitem[/^\\[1999\\]:/]", Duration::from_secs(3))
        .unwrap();
    assert!(app.screen().count("role:treeitem").unwrap() < 100);
}

#[test]
fn tree_keyboard_navigation_tracks_jsonpath() {
    let mut app = app();
    app.wait_for_within("text:/^(Paste JSON|粘贴 JSON)$/", Duration::from_secs(3))
        .unwrap();
    app.set_clipboard(Some(r#"{"a":{"child":1},"b":2}"#.into()));
    app.press("text:/^(Paste JSON|粘贴 JSON)$/").unwrap();
    app.wait_for_within("id:json-tree", Duration::from_secs(3))
        .unwrap();
    app.press("label:/^a: /").unwrap();
    app.press_key("arrowdown").unwrap();
    app.wait_for_within("text:/\\$\\.a\\.child/", Duration::from_secs(3))
        .unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("arrowdown").unwrap();
    app.wait_for_within("text:/\\$\\.b/", Duration::from_secs(3))
        .unwrap();
}

#[test]
fn home_opens_sample_and_returns_after_close() {
    let mut app = app();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    app.press("text:/^(Sample document|示例文档)$/").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.press_key("mod+w").unwrap();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
}

#[test]
fn settings_are_one_native_window_and_close_without_hiding_document() {
    let mut app = tree_test_app(r#"{"nested":{"target":42},"other":1}"#);
    app.press("role:treeitem[/^nested:/]").unwrap();
    app.type_text("id:tree-search", "target").unwrap();
    app.press("id:settings-button").unwrap();
    app.wait_for_within("id:settings-hub", Duration::from_secs(3))
        .unwrap();
    assert_eq!(app.window_ids().unwrap(), ["main", "settings"]);
    assert!(
        app.screen()
            .layout("id:doc-editor")
            .unwrap()
            .is_some_and(|l| !l.hidden)
    );
    let hub = app.screen().layout("id:settings-hub").unwrap().unwrap();
    assert!((hub.bounds.size.width.0 - 620.).abs() < 0.1);
    assert!((hub.bounds.size.height.0 - 560.).abs() < 0.1);
    assert_eq!(
        app.screen().count("id:settings-close").unwrap(),
        0,
        "no duplicate in-content window bar"
    );
    let first = app
        .screen()
        .layout("id:settings-section-0")
        .unwrap()
        .unwrap();
    assert!(
        (first.bounds.origin.y.0 - hub.bounds.origin.y.0 - 12.).abs() < 0.1,
        "sidebar must start immediately below native titlebar"
    );
    for section in 0..3 {
        let row = app
            .screen()
            .layout(&format!("id:settings-section-{section}"))
            .unwrap()
            .unwrap();
        let content = app
            .screen()
            .layout(&format!("id:settings-section-content-{section}"))
            .unwrap()
            .unwrap();
        let row_center = row.bounds.origin.y.0 + row.bounds.size.height.0 / 2.;
        let content_center = content.bounds.origin.y.0 + content.bounds.size.height.0 / 2.;
        assert!(
            (row_center - content_center).abs() < 0.1,
            "settings sidebar text/icon not centered"
        );
    }
    app.press_key("mod+,").unwrap();
    assert_eq!(
        app.window_ids().unwrap(),
        ["main", "settings"],
        "repeat opens must focus the same window"
    );
    for section in [1, 2, 0] {
        app.press(&format!("id:settings-section-{section}"))
            .unwrap();
    }
    app.press_key("escape").unwrap();
    assert_eq!(app.window_ids().unwrap(), ["main"]);
    assert!(app.screen().texts().contains(&"42"));
    app.press("id:settings-button").unwrap();
    app.wait_for_within("id:settings-hub", Duration::from_secs(3))
        .unwrap();
    app.press_window_close("settings").unwrap();
    assert_eq!(app.window_ids().unwrap(), ["main"]);
    app.press("id:settings-button").unwrap();
    app.wait_for_within("id:settings-hub", Duration::from_secs(3))
        .unwrap();
    app.press_key("mod+w").unwrap();
    assert_eq!(
        app.window_ids().unwrap(),
        ["main"],
        "Cmd-W must close settings, not document tab"
    );
    app.press("id:doc-copy").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap(),
        serde_json::json!({"nested":{"target":42},"other":1})
    );
}

#[test]
fn tabs_preserve_document_and_settings_do_not_destroy_it() {
    let mut app = app();
    app.set_clipboard(Some("{\"nested\":{\"target\":42},\"other\":1}".into()));
    app.wait_for_within("text:/^(Paste JSON|粘贴 JSON)$/", Duration::from_secs(3))
        .unwrap();
    app.press("text:/^(Paste JSON|粘贴 JSON)$/").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.press_key("mod+t").unwrap();
    app.wait_for_within(
        "text:/^(Sample document|示例文档)$/",
        Duration::from_secs(3),
    )
    .unwrap();
    app.press_key("mod+1").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.press_key("mod+,").unwrap();
    app.wait_for_within("id:settings-hub", Duration::from_secs(3))
        .unwrap();
    app.press_window_close("settings").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.type_text("id:tree-search", "target").unwrap();
    assert!(app.screen().texts().contains(&"42"));
}

#[test]
fn component_pages_preserve_editor_identity_undo_and_tab_context() {
    let mut app = tree_test_app(r#"{"first":1}"#);
    let first_editor = app.screen().id("id:doc-editor").unwrap();
    let first_tree = app.screen().id("id:json-tree").unwrap();
    app.press("id:doc-edit").unwrap();
    app.clear("id:doc-editor").unwrap();
    app.type_text("id:doc-editor", r#"{"changed":2}"#).unwrap();
    app.press("id:doc-copy").unwrap();
    assert_eq!(app.screen().clipboard(), Some(r#"{"changed":2}"#));

    app.press_key("mod+t").unwrap();
    app.wait_for_within("id:home-page", Duration::from_secs(3))
        .unwrap();
    app.set_clipboard(Some(r#"{"second":3}"#.into()));
    app.press("id:home-action-clipboard").unwrap();
    app.wait_for_within("id:doc-editor", Duration::from_secs(3))
        .unwrap();
    let second_editor = app.screen().id("id:doc-editor").unwrap();
    assert_ne!(first_editor, second_editor);
    app.press("id:doc-copy").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap(),
        serde_json::json!({"second":3})
    );

    app.press_key("mod+1").unwrap();
    app.wait_for_within("id:doc-editor", Duration::from_secs(3))
        .unwrap();
    assert_eq!(first_editor, app.screen().id("id:doc-editor").unwrap());
    assert_eq!(first_tree, app.screen().id("id:json-tree").unwrap());
    app.type_text("id:doc-editor", " ").unwrap();
    app.press_key("mod+z").unwrap();
    app.press("id:doc-copy").unwrap();
    assert_eq!(app.screen().clipboard(), Some(r#"{"changed":2}"#));
    // Undo once more reaches the edit made before switching tabs.
    app.type_text("id:doc-editor", "").unwrap();
    app.press_key("mod+z").unwrap();
    app.press("id:doc-copy").unwrap();
    assert_ne!(
        app.screen().clipboard(),
        Some(r#"{"changed":2}"#),
        "undo history must survive tab switching"
    );
    app.press_key("mod+,").unwrap();
    app.wait_for_within("id:settings-hub", Duration::from_secs(3))
        .unwrap();
    app.press_window_close("settings").unwrap();
    assert_eq!(first_editor, app.screen().id("id:doc-editor").unwrap());
    app.press_key("mod+2").unwrap();
    assert_eq!(second_editor, app.screen().id("id:doc-editor").unwrap());
    app.press("id:doc-copy").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(app.screen().clipboard().unwrap()).unwrap(),
        serde_json::json!({"second":3})
    );
}

#[test]
fn clipboard_document_opens_and_can_compare() {
    let mut app = app();
    app.wait_for_within("text:/^(Paste JSON|粘贴 JSON)$/", Duration::from_secs(3))
        .unwrap();
    app.set_clipboard(Some("{\"name\":\"你好😀\",\"value\":1}".into()));
    app.press("text:/^(Paste JSON|粘贴 JSON)$/").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
    app.press("id:doc-compare").unwrap();
    app.wait_for_within("text:/^(Side B|B 侧)$/", Duration::from_secs(3))
        .unwrap();
    app.type_text("id:diff-editor-1", "{\"name\":\"你好😀\",\"value\":2}")
        .unwrap();
    app.press("text:/^(Compare|对比)$/").unwrap();
    app.wait_for_within("text:1 changes · 0 ignored fields", Duration::from_secs(3))
        .unwrap();
    app.press_key("mod+]").unwrap();
    app.press_key("mod+w").unwrap();
    app.wait_for_within("text:/^(Raw|原文)$/", Duration::from_secs(3))
        .unwrap();
}
