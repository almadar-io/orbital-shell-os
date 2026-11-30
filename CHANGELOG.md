# Changelog

## Unreleased

- First release on npm. `orb compile --shell os` writes an seL4 root-task project with the program (`program.orb`) and its language (`language.json`) embedded; `./build.sh` in the seL4 container builds the image, and `./run-qemu.sh` boots it on QEMU's aarch64 virt board.
- Declares the IR it accepts (`orbProgram.ir`, IR 2, the IR orb 19.5 emits), so an `orb update` that checks it installs the shell only for a matching orb.
