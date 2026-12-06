//! Orbital OS shell: the program, the language it runs against and the seL4 root task that hosts the kernel, written
//! as one project. The root task (`templates/sel4-root-task`) embeds both files and answers the kernel's asks on seL4.

extern crate alloc;

pub mod shell_program;

/// The root task's host loop on the kernel's port, compiled here from the template so every build checks it against the
/// current kernel (G-ORBITAL-SHELL-OS-001).
#[path = "../templates/sel4-root-task/src/port_loop.rs"]
pub mod root_task_loop;

#[cfg(test)]
mod root_task_loop_tests;

#[cfg(test)]
mod host_twin_tests;
