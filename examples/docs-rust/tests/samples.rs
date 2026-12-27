use std::time::{Duration, SystemTime};

use nsh_core::platform::NetworkKind;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_query::online_manager;
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(root)
    };
    Headless::start(config).expect("engine starts")
}

#[component]
pub fn OfflineRoot() -> impl IntoElement {
    view()
        .child(text(|| format!("online {}", online_manager().is_online())))
        .child(docs_rust::guide_offline::offline_banner())
}

#[test]
fn offline_banner_follows_the_platform_network() {
    let mut app = start(Root::of::<OfflineRoot>());
    app.wait_for("text:1 notes").unwrap();
    app.set_environment("offline", |e| e.network.kind = NetworkKind::None)
        .unwrap();
    app.wait_for("text:online false").unwrap();
    app.set_environment("wifi", |e| e.network.kind = NetworkKind::Wifi)
        .unwrap();
    app.wait_for("text:online true").unwrap();
}

#[test]
fn error_boundary_shows_the_failure_then_recovers() {
    let mut app = start(Root::of::<
        docs_rust::guide_error_boundary::ProfileWithBoundary,
    >());
    app.wait_for("text:Failed: \"boom\"").unwrap();
    app.press("text:Try again").unwrap();
    app.wait_for("text:Ada").unwrap();
}

#[test]
fn offline_notes_queue_a_note_and_send_it_online() {
    let mut app = start(Root::of::<docs_rust::offline_notes::OfflineNotes>());
    app.wait_for("text:Initial note").unwrap();
    app.press("text:Go offline").unwrap();
    app.press("text:Save note").unwrap();
    app.wait_for("text:Queued offline").unwrap();
    app.press("text:Go online").unwrap();
    app.wait_for("text:Ready").unwrap();
}
