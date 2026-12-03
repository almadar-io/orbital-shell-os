<!-- Gap ledger for this repo: the source of truth for its open gaps. -->
# orbital-shell-os — open gaps

Every open gap this repo owns lives here. This file is the source of truth; the monorepo's `docs/Almadar_Gaps.md` only rolls it up.

- **One entry per gap:** `- **<code>** — <what is wrong and where>. <owning package> [mechanical|architectural] — <evidence, prevention rung>`.
- **Codes:** new gaps use this repo's prefix `G-ORBITAL-SHELL-OS-`. Take the "Next code" below, then bump it in the same edit. Codes are never reused or renamed.
- **Close by deleting.** Remove the entry in the same commit as the fix.

Next code: `G-ORBITAL-SHELL-OS-002`

- **G-ORBITAL-SHELL-OS-001** [mechanical] — Nothing that runs by default compiles the seL4 root task (`templates/sel4-root-task`, `orbital-core-runtime` with `default-features = false`) against the current core: no workspace crate depends on it, the crate's own tests cover only the shell program, and the end-to-end gate `tests/qemu_echo.rs` is opt-in (`ORBITAL_OS_E2E=1`), calls the installed `orb` (so on an unreleased line such as erlang it fails at `orb compile --shell os` with `ORB_LANGUAGE_DATA_INCOMPATIBLE`: the release cannot read the line's operator table) and needs the `trustworthysystems/sel4` image, which is no longer on the dev machine. Checked 2026-12-03 on the erlang line: `cargo test -p orbital-shell-os` passes (4), every kernel API `src/main.rs` calls exists, and `orb-erlang compile --shell os` on the echo fixture writes the project; the image was not built or booted. orbital-shell-os. Reproduce: `ORBITAL_OS_E2E=1 cargo test -p orbital-shell-os --test qemu_echo`. Prevention rung: (3) the gate, made to use the orb under test and run at the release check. Severity: medium. Root cause: periphery.
