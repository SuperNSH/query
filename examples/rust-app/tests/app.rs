use std::time::SystemTime;

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

#[component]
pub fn TestApp() -> impl IntoElement {
    rust_app::screen()
}

fn start() -> Result<Headless, String> {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<TestApp>())
    };
    let mut app = Headless::start(config).map_err(|e| format!("the engine did not start: {e}"))?;
    app.wait_for("text:saved 0")?;
    Ok(app)
}

#[test]
fn the_query_loads_and_a_mutation_invalidates_it() -> Result<(), String> {
    let mut app = start()?;
    app.press("id:save").map_err(|e| e.to_string())?;
    app.wait_for("text:saved 1")?;
    Ok(())
}
