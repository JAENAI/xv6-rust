# xv6-rust

An experimental rewrite of the xv6 teaching operating system in Rust.

The goal of this project is to study operating-system design by translating
xv6's small, readable C kernel into a similarly understandable Rust kernel.
This is a learning project and a trial run, not a production operating
system or an official xv6 port.

## Goals

- Understand the design and implementation of a small Unix-like kernel.
- Preserve xv6's simple structure and educational value where practical.
- Learn how Rust's ownership, borrowing, enums, and type system apply to
  kernel code.
- Make low-level invariants explicit instead of relying on undocumented C
  conventions.
- Keep each translation step small enough to compare with the original xv6
	implementation.

## Planned scope

The project will be developed incrementally, roughly following xv6's major
subsystems:

1. Boot and early kernel initialization
2. Console and serial I/O
3. Physical and virtual memory management
4. Page tables and address-space setup
5. Interrupts, traps, and system calls
6. Processes, scheduling, and context switching
7. File descriptors and the file system
8. User programs and a small shell

The exact order may change as the implementation exposes interesting design
questions. Correctness and clarity are more important than matching the C
source line for line.

## Design principles

- **Educational first:** prefer code that is easy to inspect and explain.
- **Small steps:** keep the kernel bootable and testable as development
  progresses.
- **Explicit unsafe code:** isolate hardware access, context switching, and
  other operations that Rust cannot verify.
- **Document invariants:** explain ownership and synchronization assumptions
  at the boundary where they matter.
- **Compare, then improve:** use xv6 as the reference implementation while
  allowing Rust-appropriate designs where they make the code clearer.

## Status

This project is at the planning stage. The repository currently contains no
kernel implementation. APIs, target architecture, boot process, and build
commands will be documented here as they become established.

## Relationship to xv6

xv6 is the reference implementation and teaching material for this project.
The Rust version is intended to be an independent learning exercise rather
than a drop-in replacement. Readers should consult the original xv6 source,
book, and documentation to understand the design being translated.

## Contributions and experiments

Small experiments, notes, tests, and design discussions are welcome. When
adding a subsystem, describe:

- the corresponding xv6 component;
- the kernel invariants the Rust code must maintain;
- which operations require `unsafe` and why; and
- how the subsystem can be tested or observed.

Because the project is exploratory, interfaces may change while the kernel's
overall structure is still being discovered.
