//! The root task's host loop on the kernel's host port (P-058 step 11 W13): the root task posts its start, the answers to
//! the kernel's asks, the completions its interrupt lines bring and a wake at the instant the kernel names, and takes what
//! comes out. It sequences nothing: which work runs next, which ticks fire and when to wake are the kernel's. The orbital
//! shell-os crate compiles this file too, so every default test build checks it against the current kernel.

use alloc::string::String;
use alloc::vec::Vec;
use orbital_core_base::protocols::ProtocolSide;
use orbital_core_base::value::Value;
use orbital_core_runtime::embed::host_port::{HostPort, Origin, PortIn, PortOut};
use orbital_core_runtime::resumable::{CallSite, IoAnswer, IoReply, IoRequest};

/// What the root task's machine gives the loop: raw I/O, a clock, and a wait on its interrupt lines.
pub trait Board {
    /// Answer one ask with raw I/O.
    fn answer(&self, request: &IoRequest) -> IoAnswer;
    /// Milliseconds on the board's monotonic clock.
    fn now_ms(&self) -> u64;
    /// Block until a granted line fires or the clock reaches `deadline_ms`; the completions of the keyed calls the fired
    /// lines answer (call site, key, outcome).
    fn wait(&self, deadline_ms: Option<u64>) -> Vec<(CallSite, String, Value)>;
    /// A reply the kernel refused: the host only reports it.
    fn refused(&self, origin: &Origin, message: &str);
}

/// The loop: the board and the instant the kernel last named.
pub struct RootLoop<'a, B: Board> {
    board: &'a B,
    wake_at: Option<u64>,
}

impl<'a, B: Board> RootLoop<'a, B> {
    /// Post the start on `side` on the frame `entity_id` and settle what it asks.
    pub fn boot(port: &mut HostPort, board: &'a B, side: ProtocolSide, entity_id: Option<&str>) -> Self {
        let mut root = RootLoop { board, wake_at: None };
        root.post(port, PortIn::Boot { side, entity_id: entity_id.map(String::from) });
        root
    }

    /// One wait: the interrupts that fired are posted as completions, else the named instant came and a wake is posted.
    pub fn turn(&mut self, port: &mut HostPort) {
        let fired = self.board.wait(self.wake_at);
        if fired.is_empty() {
            if self.wake_at.is_some_and(|at| self.board.now_ms() >= at) {
                self.post(port, PortIn::Wake);
            }
            return;
        }
        for (site, key, outcome) in fired {
            self.post(port, PortIn::Completion { site, key, outcome: Ok(outcome) });
        }
    }

    fn post(&mut self, port: &mut HostPort, input: PortIn) {
        port.post(input, self.board.now_ms());
        while let Some(out) = port.take() {
            match out {
                PortOut::Asks { flight, requests, .. } => {
                    let replies = requests.iter().map(|pending| IoReply { id: pending.id, answer: self.board.answer(&pending.request) }).collect();
                    port.post(PortIn::Answer { flight, replies }, self.board.now_ms());
                }
                PortOut::Reply { origin, result: Err(refusal), .. } => self.board.refused(&origin, &refusal.to_string()),
                PortOut::Reply { .. } => {}
                PortOut::Relayed { items } => {
                    for item in items {
                        port.server().kernel().live_release(item);
                    }
                }
                PortOut::NextWake { in_ms } => self.wake_at = in_ms.map(|in_ms| self.board.now_ms() + in_ms),
            }
        }
    }
}
