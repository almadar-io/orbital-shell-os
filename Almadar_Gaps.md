<!-- Gap ledger for this repo: the source of truth for its open gaps. -->
# orbital-shell-os — open gaps

Every open gap this repo owns lives here. This file is the source of truth; the monorepo's `docs/Almadar_Gaps.md` only rolls it up.

- **One entry per gap:** `- **<code>** — <what is wrong and where>. <owning package> [mechanical|architectural] — <evidence, prevention rung>`.
- **Codes:** new gaps use this repo's prefix `G-ORBITAL-SHELL-OS-`. Take the "Next code" below, then bump it in the same edit. Codes are never reused or renamed.
- **Close by deleting.** Remove the entry in the same commit as the fix.

Next code: `G-ORBITAL-SHELL-OS-005`

- **G-ORBITAL-SHELL-OS-004** [mechanical] — The seL4 root task busy-waits for a deadline: `wait_for_interrupts` (`templates/sel4-root-task/src/devices.rs`) spins on `notification.poll()` and `spin_loop()` until `clock_millis()` passes the deadline, because the image binds no timer line, burning the core it runs on. Found 2026-12-13 by a read-only pillar scan. Owner: orbital-shell-os (sel4 template). Reproduce: arm a tick on the seL4 image and read CPU. Prevention rung: none (a review finding). Pillar: 2. Severity: medium. Root cause: one-off. Evidence: finding. Validate-preventable: no.
  2026-12-13: tabled by the owner, outside the kernel freeze plan. A fix needs a timer the root task can block on: the image builds non-MCS seL4 with the hypervisor on (`build.sh`, qemu-arm-virt), so no timeout API and no bindable generic-timer line; options are an MCS kernel build or a separate board timer (PL031 counts whole seconds).
  2026-12-23 severity re-judged by one rubric, low to medium: seL4 image busy-waits, burning a core; performance, experimental host.
- **G-ORBITAL-SHELL-OS-001** [mechanical] — Nothing on the dev machine compiles or boots the seL4 image: the root task's kernel half is now compiled by `cargo test -p orbital-shell-os` (it builds `templates/sel4-root-task/src/port_loop.rs` against current core since P-058 step 11 W13, 2026-12-04), but its seL4 half (`main.rs`, `devices.rs`, written against rust-sel4 v5.0.0, `Notification::poll` unverified) is only built by the opt-in end-to-end gate `tests/qemu_echo.rs` (`ORBITAL_OS_E2E=1`), which calls the installed `orb` (an unreleased line fails at `orb compile --shell os` with `ORB_LANGUAGE_DATA_INCOMPATIBLE`) and needs the `trustworthysystems/sel4` image, no longer on the dev machine. orbital-shell-os. Reproduce: `ORBITAL_OS_E2E=1 cargo test -p orbital-shell-os --test qemu_echo`. Prevention rung: (3) the gate, made to use the orb under test and run at the release check. Pillar: none. Severity: medium. Root cause: OK24.

- **G-ORBITAL-SHELL-OS-003** [mechanical] — The seL4 root task waits for its next tick by spinning: `templates/sel4-root-task/src/devices.rs` `wait_for_interrupts(Some(deadline))` polls the notification until the generic timer's count reaches the deadline, because the image binds no timer interrupt, so an idle Orbital OS image with a ticking program keeps its core busy (found at P-058 step 11 W13, 2026-12-04). orbital-shell-os. Fix: bind the virtual timer's PPI to the notification and program its compare value to the deadline, then block in `wait`. Reproduce: boot a ticking program, watch QEMU's CPU. Prevention rung: none of 1-3 (host substrate); the qemu gate with a ticking fixture measures idle CPU. Pillar: 2. Severity: medium. Root cause: OK24.
  2026-12-23 severity re-judged by one rubric, low to medium: Idle seL4 image keeps core busy; performance, experimental host.
