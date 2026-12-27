//! The root task of an Orbital OS image. seL4 hands it every capability at boot; it serves the orbital-core kernel on the
//! embedded program through the kernel's host port and answers the kernel's asks: device operators against the program's
//! `dev` grants (a mapped register window, a bound interrupt line), rows from its in-memory store. It decides nothing.

#![no_std]
#![no_main]

extern crate alloc;

mod devices;
mod port_loop;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use orbital_core_base::protocols::ProtocolSide;
use orbital_core_base::schema::types::OrbitalSchema;
use orbital_core_base::value::Value;
use orbital_core_runtime::embed::host_port::{HostPort, Origin};
use orbital_core_runtime::embed::EmbeddedServer;
use orbital_core_runtime::resumable::{BlockingHost, CallSite, IoAnswer, IoRequest};
use orbital_core_runtime::InMemoryEntityCache;
use port_loop::{Board, RootLoop};
use sel4_root_task::{root_task, Never};

const PROGRAM: &str = include_str!("../program.orb");
const LANGUAGE: &str = include_str!("../language.json");

/// The machine: its devices, against the program's grants, and the rows it keeps in memory.
struct Machine {
    devices: devices::Devices,
    grants: orbital_core_base::os_grants::OsGrants,
    rows: Arc<InMemoryEntityCache>,
}

impl Board for Machine {
    fn answer(&self, request: &IoRequest) -> IoAnswer {
        match request {
            IoRequest::Os { .. } => self.devices.answer(&self.grants, request),
            other => BlockingHost { source: self.rows.as_ref(), service: None, substrate: None }.answer(other),
        }
    }

    fn now_ms(&self) -> u64 {
        devices::clock_millis() as u64
    }

    fn wait(&self, deadline_ms: Option<u64>) -> Vec<(CallSite, String, Value)> {
        self.devices.wait_for_interrupts(deadline_ms)
    }

    fn refused(&self, origin: &Origin, message: &str) {
        sel4::debug_println!("refused {origin:?}: {message}");
    }
}

#[root_task(stack_size = 4 * 1024 * 1024, heap_size = 128 * 1024 * 1024)]
fn main(bootinfo: &sel4::BootInfoPtr) -> sel4::Result<Never> {
    orbital_core_base::time_util::install_clock(devices::clock_millis);
    orbital_core_base::identity::install_process_seed(devices::counter_seed());
    orbital_core_eval::language_loader::install_language_bundle(LANGUAGE).expect("the embedded language bundle installs");

    let schema: OrbitalSchema = serde_json::from_str(PROGRAM).expect("the embedded program is a resolved schema");
    let server = EmbeddedServer::new(schema, orbital_core_runtime::config::HostScheduler::CallingThread).expect("the program registers");
    let grants = server.os_grants();
    let machine = Machine { devices: devices::Devices::claim(bootinfo, &grants), grants, rows: Arc::new(InMemoryEntityCache::new()) };
    let mut port = HostPort::new(server);

    let mut root = RootLoop::boot(&mut port, &machine, ProtocolSide::Start, Some(orbital_core_runtime::process_result::RUNTIME_SINGLETON));
    loop {
        root.turn(&mut port);
    }
}
