//! The host twin scenarios (`host-twins/*.twin.json`, P-058 W19) played through the root task's loop: `RootLoop::boot` and
//! `turn` on the fake board's clock, compared with each step's expect. The scenario folder is `ALMADAR_HOST_TWINS_DIR`
//! and `ORB_BIN` lowers its program (`orb resolve`); a test run without either fails, a skip would hide the missing runner.

use crate::root_task_loop::RootLoop;
use crate::root_task_loop_tests::FakeBoard;
use orbital_core_base::protocols::ProtocolSide;
use orbital_core_base::schema::types::OrbitalSchema;
use orbital_core_runtime::embed::host_port::HostPort;
use orbital_core_runtime::embed::EmbeddedServer;
use orbital_core_runtime::process_result::RUNTIME_SINGLETON;
use serde_json::{json, Map, Value as Json};
use std::path::PathBuf;
use std::process::Command;

/// Step kinds the root task cannot play, each with why. Anything not here and not played is a failure.
const NOT_APPLICABLE: [(&str, &str); 4] = [
    ("mount", "the root task has no viewer: RootLoop takes no route mount and opens no live stream"),
    ("dispatch", "RootLoop's inputs are boot, completion and wake; it posts no host dispatch"),
    ("endSession", "a session ends when its viewer's live stream closes, and the root task has no viewer"),
    ("complete", "no completion ask exists in this scenario; the board's interrupt lines are the completions"),
];

/// Expect keys the loop does not surface: it drops every successful reply and the board is told only refusals.
const NOT_OBSERVED: [(&str, &str); 4] = [
    ("outcomes", "RootLoop drops PortOut::Reply Ok, so the hops are not seen"),
    ("emitted", "RootLoop drops PortOut::Reply Ok, so the emits are not seen"),
    ("rendered", "RootLoop drops PortOut::Reply Ok, so the renders are not seen"),
    ("schedule", "the recorded schedule needs the kernel followed from the host, which the root task does not do"),
];

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: the host twin runner needs it (ALMADAR_HOST_TWINS_DIR names the host-twins fixture folder, ORB_BIN the orb that lowers its program)"))
}

fn twin_of(dir: &PathBuf, file: &str) -> Json {
    serde_json::from_str(&std::fs::read_to_string(dir.join(file)).expect("the twin file reads")).expect("the twin file is JSON")
}

fn lowered(dir: &PathBuf, twin: &Json) -> OrbitalSchema {
    let out = std::env::temp_dir().join(format!("host-twin-os-{}.orb", std::process::id()));
    let status = Command::new(env("ORB_BIN")).arg("resolve").arg(dir.join(twin["program"].as_str().expect("the twin names its program"))).arg("-o").arg(&out).status().expect("orb resolve runs");
    assert!(status.success(), "orb resolve refused the twin program");
    orbital_core_base::json_value::program_from_json(&std::fs::read(&out).expect("the resolved program reads")).expect("the resolved program is a schema")
}

/// `twin`'s boot and wake steps through the root loop: each played step's differences from its expect, by step index.
fn play(twin: &Json, schema: OrbitalSchema) -> Vec<String> {
    let mut port = HostPort::new(EmbeddedServer::new(schema, orbital_core_runtime::config::HostScheduler::CallingThread).expect("the twin program registers"));
    let board = FakeBoard::new();
    board.clock.set(twin["clock"]["start"].as_u64().expect("the twin names its clock start"));
    let mut root = None;
    let (mut differences, mut named, mut refused) = (Vec::new(), None, 0);
    for (index, step) in twin["steps"].as_array().expect("steps").iter().enumerate() {
        let kind = step["do"].as_str().expect("a step names what it does");
        let mut actual = Map::new();
        match kind {
            "boot" => root = Some(RootLoop::boot(&mut port, &board, ProtocolSide::Start, Some(RUNTIME_SINGLETON))),
            "wake" => {
                let at = step["at"].as_u64().expect("a wake names its instant");
                board.clock.set(at);
                let before = board.deadlines.borrow().len();
                root.as_mut().expect("a boot comes before a wake").turn(&mut port);
                let waited = board.deadlines.borrow()[before];
                if waited != named {
                    differences.push(format!("{}/{index}/os wake waited for {waited:?}, the kernel had named {named:?}", twin["id"]));
                }
            }
            other => {
                assert!(NOT_APPLICABLE.iter().any(|(kind, _)| *kind == other), "no runner for step `{other}`, and it is not listed as not applicable");
                continue;
            }
        }
        let now = board.clock.get();
        named = port.server().next_wake_in_ms(now).map(|ms| now + ms);
        if step["expect"].get("nextWakeAt").is_some() {
            actual.insert("nextWakeAt".into(), json!(named));
        }
        if let Some(states) = step["expect"]["states"].as_object() {
            let held = states.keys().map(|t| (t.clone(), json!(port.server().get_state(t, None)))).collect();
            actual.insert("states".into(), Json::Object(held));
        }
        let refusals = board.refusals.borrow();
        if refusals.len() > refused {
            actual.insert("refusal".into(), json!(&refusals[refused..]));
        }
        refused = refusals.len();
        let expect = step["expect"].as_object().expect("a step has an expect");
        for key in expect.keys().chain(actual.keys()).collect::<std::collections::BTreeSet<_>>() {
            if NOT_OBSERVED.iter().any(|(not_seen, _)| not_seen == key) || expect.get(key) == actual.get(key) {
                continue;
            }
            differences.push(format!("{}/{index}/os {kind} `{key}`: expected {} got {}", twin["id"], expect.get(key).map_or("nothing".into(), Json::to_string), actual.get(key).map_or("nothing".into(), Json::to_string)));
        }
    }
    differences
}

#[test]
fn the_process_model_twin_plays_on_the_root_task_loop_as_recorded() {
    let dir = PathBuf::from(env("ALMADAR_HOST_TWINS_DIR"));
    let twin = twin_of(&dir, "process-model.twin.json");
    let differences = play(&twin, lowered(&dir, &twin));
    assert!(differences.is_empty(), "the root task loop differs from the twin:\n{}", differences.join("\n"));
}

#[test]
fn control_a_twin_expecting_a_wake_the_kernel_did_not_name_names_the_step() {
    let dir = PathBuf::from(env("ALMADAR_HOST_TWINS_DIR"));
    let mut twin = twin_of(&dir, "process-model.twin.json");
    twin["steps"][7]["expect"]["nextWakeAt"] = json!(1767225603000u64);
    let differences = play(&twin, lowered(&dir, &twin));
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert!(differences[0].starts_with("\"process-model\"/7/os wake `nextWakeAt`"), "{differences:?}");
}
