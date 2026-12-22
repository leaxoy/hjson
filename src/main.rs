//! Runs HJson on the OS-native NSH backend; no GPUI or JavaScript runtime.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

fn main() -> impl std::process::Termination {
    install_logger();
    platform::run_app(
        platform::AppSource::Rust(
            platform::Root::of::<hjson::App>()
                .translations(hjson::i18n::translations())
                .app_id("com.leaxoy.hjson")
                .url_schemes(["file"])
                .app_info_json(include_str!("../nsh.json")),
        ),
        platform::AppOptions {
            title: "HJson — JSON Viewer".into(),
            app_id: "com.leaxoy.hjson".into(),
            size: (1280, 860),
            #[cfg(target_os = "macos")]
            keep_alive_on_close: true,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            single_instance: true,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            file_types: nsh_core::file_type::file_types_from_json(
                &serde_json::from_str::<serde_json::Value>(include_str!("../nsh.json"))
                    .expect("valid nsh.json")["fileTypes"],
            ),
            ..Default::default()
        },
    )
}

/// NSH's logger: the levels `RUST_LOG` names, a rolling `app.log` in the
/// app's data directory, and stderr.
fn install_logger() {
    let mut logging = nsh_engine::logging::LogOptions::default();
    logging.directory = nsh_engine::logging::log_directory("com.leaxoy.hjson", None, None);
    logging.output = Some(Box::new(|r| {
        eprintln!("{} {}: {}", r.level(), r.target(), r.args());
    }));
    nsh_engine::logging::install(logging);
}
