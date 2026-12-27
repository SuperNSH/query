use std::time::{Duration, SystemTime};

use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

#[test]
fn quick_start_loads_todos() {
    let mut app = start(Root::of::<docs_rust::quick_start::TodoList>());
    app.wait_for("text:Ship docs, Verify samples").unwrap();
}

#[test]
fn todo_app_creates_edits_and_deletes() {
    let mut app = start(Root::of::<docs_rust::todo_app::TodoApp>());
    app.wait_for("text:[ ] Read the docs").unwrap();
    app.press("text:Toggle first").unwrap();
    app.wait_for("text:[x] Read the docs").unwrap();
    app.press("text:Rename first").unwrap();
    app.wait_for("text:[x] Updated").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("text:[ ] Write examples | [x] Updated")
        .unwrap();
    app.press("text:Delete first").unwrap();
    app.wait_for("text:[ ] Write examples").unwrap();
}
