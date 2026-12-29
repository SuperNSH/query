#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod todos;

use nsh_core::element::desktop::window;
use nsh_core::prelude::*;
#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;
use todos::todo_list;

#[component]
fn App() -> impl IntoElement {
    window().id("main").content(todo_list)
}

fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<App>()),
        platform::AppOptions {
            title: "Todos".to_owned(),
            size: (480, 320),
            ..Default::default()
        },
    )
}
