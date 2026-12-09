# The stranger cadence

The release's whole claim is that a stranger, given this repository and nothing else, can build
the crate and run its proofs from the README alone. A real agent runs that check on a
cadence, and the weekly `stranger cadence` job fails when the
last run is past 28 days.

What a run is:

1. Clone the repository fresh.
2. Follow the README and nothing else: build, test, and run the proofs.
   The README must name the build and test commands (with any feature a test target needs), the
   bare-metal build with `rustup target add`, the Kani install before the first `cargo kani`, how
   long the proofs take and how to run one harness, what a passing run prints that looks alarming,
   how to run and revert one falsification patch, and how to check the minimum Rust version.
   Each one it lacks is a finding.
3. Note every place the README lied, omitted, or assumed. Those are findings against the README,
   not against the stranger.
4. Record the date on the line below.

Last run: 2026-12-09

## What the last run did

A fresh clone of `main` at 31d21b4 and the README, in a scratch directory with its own empty Cargo
and rustup directories, on a shared 80-core x86_64 Linux host. Rust came from rustup.rs, and the run
followed "Building and testing" and its subsections command by command.

- `cargo build` and `cargo test` pass: 8 unit tests and 6 doctests. `cargo build --lib` passes for
  `riscv64imac-unknown-none-elf`, `aarch64-unknown-none-softfloat` and `x86_64-unknown-none`.
- The Kani install took 4 seconds and setup 22. `cargo kani` ends with `Complete - 2 successfully
  verified harnesses, 0 failures, 2 total.` in under 2 seconds at a peak of 180 megabytes. One
  harness by its full path passes; Kani refuses a bare name.
- Each of the two falsification patches applies with `patch -p1` and no offset, turns its harness
  red at the assertion its opening lines name, and exits 1. `git checkout -- src` leaves
  `git status` clean after each.
- `cargo +1.85 test` and `cargo +1.85 build --lib --target x86_64-unknown-none` pass.

Findings, all against the README and fixed with this record:

- It gave no download size or time for Kani. It now gives both.
- It said the model checker used about 130 megabytes; the run measured 180. It says 180.
- It did not say that Kani refuses a bare harness name. It now says so, with the message.

