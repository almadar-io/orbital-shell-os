//! G-ORBITAL-SHELL-OS-002, P-058 step 11 W13: the root task's loop on the host port boots the program and fires its ticks
//! at the instant the kernel names, on a board whose wait reaches the deadline it is given.

use crate::root_task_loop::{Board, RootLoop};
use orbital_core_base::protocols::ProtocolSide;
use orbital_core_base::schema::types::OrbitalSchema;
use orbital_core_base::value::Value;
use orbital_core_runtime::embed::host_port::{HostPort, Origin};
use orbital_core_runtime::embed::EmbeddedServer;
use orbital_core_runtime::resumable::{BlockingHost, CallSite, IoAnswer, IoRequest};
use orbital_core_runtime::InMemoryEntityCache;
use serde_json::json;
use std::cell::{Cell, RefCell};

pub(crate) struct FakeBoard {
    pub(crate) clock: Cell<u64>,
    pub(crate) deadlines: RefCell<Vec<Option<u64>>>,
    pub(crate) refusals: RefCell<Vec<String>>,
    rows: InMemoryEntityCache,
}

impl FakeBoard {
    pub(crate) fn new() -> Self {
        FakeBoard { clock: Cell::new(0), deadlines: RefCell::default(), refusals: RefCell::default(), rows: InMemoryEntityCache::new() }
    }
}

impl Board for FakeBoard {
    fn answer(&self, request: &IoRequest) -> IoAnswer {
        BlockingHost { source: &self.rows, service: None, substrate: None }.answer(request)
    }

    fn now_ms(&self) -> u64 {
        self.clock.get()
    }

    /// No line fires on this board: a wait with a deadline returns at it, one without returns at once.
    fn wait(&self, deadline_ms: Option<u64>) -> Vec<(CallSite, String, Value)> {
        self.deadlines.borrow_mut().push(deadline_ms);
        if let Some(deadline) = deadline_ms {
            self.clock.set(self.clock.get().max(deadline));
        }
        Vec::new()
    }

    fn refused(&self, origin: &Origin, message: &str) {
        self.refusals.borrow_mut().push(format!("{origin:?}: {message}"));
    }
}

fn program(ticks: bool) -> OrbitalSchema {
    let beat = if ticks { json!([{ "name": "beat", "interval": 10, "effects": [["emit", "PULSE", {}]] }]) } else { json!([]) };
    serde_json::from_value(json!({
        "name": "device", "typeContractVersion": 1,
        "orbitals": [{
            "name": "Main",
            "entity": { "name": "Clock", "persistence": "runtime", "fields": [{ "name": "id", "type": "string" }] },
            "traits": [
                { "name": "Ticker", "linkedEntity": "Clock", "emits": [{ "event": "PULSE" }], "ticks": beat,
                  "stateMachine": { "states": [{ "name": "idle", "isInitial": true }], "events": [{ "key": "INIT", "name": "INIT" }],
                    "transitions": [{ "from": "idle", "to": "idle", "event": "INIT" }] } },
                { "name": "Counter", "linkedEntity": "Clock",
                  "listens": [{ "event": "PULSE", "triggers": "PULSED", "source": { "kind": "trait", "trait": "Ticker" } }],
                  "stateMachine": { "states": [{ "name": "idle", "isInitial": true }, { "name": "pulsed" }], "events": [{ "key": "INIT", "name": "INIT" }],
                    "transitions": [{ "from": "idle", "to": "idle", "event": "INIT" }, { "from": "idle", "to": "pulsed", "event": "PULSED" }] } }
            ],
            "pages": [{ "name": "Device", "path": "", "protocol": "boot", "traits": [{ "ref": "Ticker" }, { "ref": "Counter" }] }]
        }]
    }))
    .unwrap()
}

#[test]
fn a_root_task_on_the_port_fires_its_programs_tick_at_the_instant_the_kernel_names() {
    let mut port = HostPort::new(EmbeddedServer::new(program(true), orbital_core_runtime::config::HostScheduler::CallingThread).unwrap());
    let board = FakeBoard::new();
    let mut root = RootLoop::boot(&mut port, &board, ProtocolSide::Start, None);
    assert_eq!(port.server().get_state("Counter", None), "idle");
    for _ in 0..4 {
        root.turn(&mut port);
    }
    assert!(board.refusals.borrow().is_empty(), "{:?}", board.refusals.borrow());
    assert_eq!(port.server().get_state("Counter", None), "pulsed", "the tick fired on a wake at the named instant");
    assert!(board.deadlines.borrow().iter().all(Option::is_some), "every wait had the kernel's next instant: {:?}", board.deadlines.borrow());
}

#[test]
fn control_a_root_task_whose_program_declares_no_tick_waits_with_no_deadline() {
    let mut port = HostPort::new(EmbeddedServer::new(program(false), orbital_core_runtime::config::HostScheduler::CallingThread).unwrap());
    let board = FakeBoard::new();
    let mut root = RootLoop::boot(&mut port, &board, ProtocolSide::Start, None);
    root.turn(&mut port);
    assert_eq!(*board.deadlines.borrow(), [None]);
    assert_eq!(port.server().get_state("Counter", None), "idle");
}

#[test]
fn a_root_task_booted_on_the_kernels_singleton_frame_fires_the_tick_like_one_booted_on_none() {
    let mut port = HostPort::new(EmbeddedServer::new(program(true), orbital_core_runtime::config::HostScheduler::CallingThread).unwrap());
    let board = FakeBoard::new();
    let mut root = RootLoop::boot(&mut port, &board, ProtocolSide::Start, Some(orbital_core_runtime::process_result::RUNTIME_SINGLETON));
    for _ in 0..4 {
        root.turn(&mut port);
    }
    assert!(board.refusals.borrow().is_empty(), "{:?}", board.refusals.borrow());
    assert_eq!(port.server().get_state("Counter", None), "pulsed");
}
