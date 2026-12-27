use std::time::{Duration, SystemTime};

use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

#[test]
fn a_remount_refetches_only_once_the_data_is_stale() {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000)),
        ..EngineConfig::new(Root::of::<docs_rust::guide_testing_screen::TestingScreen>())
    };
    let mut app = Headless::start(config).expect("engine starts");
    app.wait_for("text:item-1").unwrap();

    app.press("text:Hide").unwrap();
    app.press("text:Show").unwrap();
    app.wait_for("text:item-1").unwrap();

    app.press("text:Hide").unwrap();
    app.run_for(Duration::from_secs(31)).unwrap();
    app.press("text:Show").unwrap();
    app.wait_for("text:item-2").unwrap();
}
