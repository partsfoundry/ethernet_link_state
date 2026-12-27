# ethernet_link_state

[![check](https://github.com/partsfoundry/ethernet_link_state/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/ethernet_link_state/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/ethernet_link_state/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/ethernet_link_state/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/ethernet_link_state#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](https://github.com/partsfoundry/ethernet_link_state/blob/main/Cargo.toml)

Whether an Ethernet link is up, and at what speed and duplex: the one report every Ethernet driver
gives, as four small types. The crate is `no_std`, has no dependency and contains no `unsafe` code.

## What it does

A network driver learns the state of its link from its hardware. A driver with a physical (PHY)
layer device decodes the PHY's registers; a driver whose media access controller (MAC) holds the
resolved speed reads that register; a paravirtual driver reads what the host tells it. Each then
reports the same thing. Code above the driver, such as a network stack, a status display or a
bonding driver, reads it without knowing which hardware sits below.

- `Link` is `Down`, or `Up(Up)`. It is `#[non_exhaustive]`, so a later interface state can join it
  without breaking a caller.
- `Up` holds the speed and the duplex of a link that carries frames. Its fields are private:
  `Up::new(speed, duplex)` builds one and `speed()` and `duplex()` read it, all `const fn`. Each is
  an `Option`, and `None` means the driver does not know.
- `MegabitsPerSecond` wraps a `u32`. `new` checks nothing, since every value is a rate, and `get`
  hands it back. It orders by its number, so `speed >= Some(MegabitsPerSecond::new(1000))` asks
  for a gigabit or faster.
- `Duplex` is `Half` or `Full`, and `#[non_exhaustive]` too.
- Every type derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash`.
- Under `cfg(kani)`, each type implements `kani::Arbitrary`, so a proof of a register decode in
  another crate writes `kani::any::<Link>()`. Kani supplies that crate, so this adds no dependency.

A stated speed of zero is `Some(MegabitsPerSecond::new(0))`, a known rate, and a driver gives `None`
where the device states no speed or a value its specification makes unknown. The virtio network
device, for one, reports its speed in megabits per second. The virtio specification lets a device
state a speed from 0 to 0x7fffffff and makes a driver treat any value above 0x7fffffff as unknown.
A virtio driver maps 0x80000000 through 0xffffffff to `None` and every value up to 0x7fffffff to
`Some`.

## EXAMPLES

```rust
use ethernet_link_state::{Duplex, Link, MegabitsPerSecond, Up};

let link = Link::Up(Up::new(Some(MegabitsPerSecond::new(1000)), Some(Duplex::Full)));

match link {
    Link::Down => println!("no carrier"),
    Link::Up(up) => {
        let speed = up.speed().map(MegabitsPerSecond::get);
        assert_eq!(speed, Some(1000));
        assert_eq!(up.duplex(), Some(Duplex::Full));
    }
    // `Link` is non_exhaustive: a later version may add a state.
    _ => println!("a state this reader does not know"),
}
```

A paravirtual device that reports neither speed nor duplex is still up:

```rust
use ethernet_link_state::{Link, Up};

let link = Link::Up(Up::new(None, None));
assert_ne!(link, Link::Down);
```

## What is proven

Two [Kani](https://github.com/model-checking/kani) harnesses, in `mod verification` at the end of
`src/lib.rs`.

- `up_hands_back_what_it_was_built_from`: for any speed, zero and unknown included, and any duplex,
  unknown included, `Up::new` followed by `speed()` and `duplex()` answers exactly what went in.
- `megabits_per_second_keeps_every_value_and_its_order`: every `u32` comes back out of
  `MegabitsPerSecond` unchanged, and two rates compare as their numbers do.

Each harness has a patch in `falsifications/` that breaks the property it proves, and the proof
fails on the patched code. The derived traits lie outside the proofs; the unit tests cover them.

## What it leaves out, on purpose

- No unknown state in `Link`. A driver that has not yet looked at its link says so in its own type,
  and a read that fails returns the driver's own error. Unknown speed and duplex are `None` in `Up`.
- No register decoding. Which bits of which register hold the speed differs from one PHY and one MAC
  to the next, and the decoding belongs to the driver that knows its device.
- No flow control, loopback or leader and follower role. `Up` keeps its fields private so that a
  later version can add an accessor without breaking a caller.
- No named speeds. A constant for each Ethernet rate would need a new version for every new rate,
  and `MegabitsPerSecond::new(2500)` already says it.

## Building and testing

```sh
cargo build
cargo test
rustup target add x86_64-unknown-none aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none   # also aarch64-unknown-none-softfloat, riscv64imac-unknown-none-elf
```

Run `rustup target add` once, before the first bare-metal build. Without it, that build stops with
`can't find crate for core`. The tests run on the host in a fraction of a second. The crate has no
features, so a plain `cargo test` runs every test.

### Running the proofs

The proofs need Kani, which `rustup` does not install. Install it once, with network access. Run
`cargo install --locked kani-verifier --version 0.68.0`, then `cargo kani setup`, which downloads a
model checker. The install took 4 seconds and setup 22 on one machine, and Kani then held about
485 megabytes in `~/.kani` and its nightly toolchain 2 gigabytes in `~/.rustup`. CI uses version
0.68.0, and another version may verify differently.

Then `cargo kani`, from the crate's directory, runs both harnesses. On one development machine that
took about two seconds after the first compile, and the model checker used about 180 megabytes. To
run one harness, give its full path and `--exact`. Kani refuses a bare name such as
`up_hands_back_what_it_was_built_from` with `Failed to match the following harness(es)`:

```sh
cargo kani --harness verification::up_hands_back_what_it_was_built_from --exact
```

A passing run prints several lines that look alarming. All of them are expected:

- `warning: use of an unstable feature`, about `#![feature(register_tool)]`, which Kani sets.
- `warning: Found the following unsupported constructs`, followed by "Verification will fail if
  one or more of these constructs is reachable". A run that ends in `VERIFICATION:- SUCCESSFUL`
  never reached them.
- `aborting path on assume(false)` lines, and checks described as unreachable code. They report
  paths that cannot run, and they are no failure.
- Future-compatibility warnings from the toolchain Kani ships.

Trust the last line of the run: `Complete - 2 successfully verified harnesses, 0 failures, 2 total.`

### Running one falsification patch

```sh
patch -p1 --no-backup-if-mismatch < falsifications/verification.up_hands_back_what_it_was_built_from.patch
cargo kani --harness verification::up_hands_back_what_it_was_built_from --exact   # ends VERIFICATION:- FAILED
git checkout -- src
```

The harness name is the part of the patch's file name after `verification.`. The run ends with
`Complete - 0 successfully verified harnesses, 1 failures, 1 total.`, and the failed check is
`assertion failed: up.speed() == speed`: the patched `speed()` answers `None` for a stated speed of
zero. `git checkout -- src` reverts the patch.

## Prior art

OpenBSD keeps the same vocabulary apart from its PHY drivers. Its `sys/net/if.h` holds an
interface's link state (`LINK_STATE_DOWN`, `LINK_STATE_UP`, `LINK_STATE_HALF_DUPLEX`,
`LINK_STATE_FULL_DUPLEX`) and its rate (`ifi_baudrate`). Its `sys/net/if_media.h` names the duplex
(`IFM_FDX`, `IFM_HDX`), and `ukphy_status` in `sys/dev/mii/ukphy_subr.c` decodes a generic PHY into
those words. Request for Comments (RFC) 2863
reports an interface's state as `ifOperStatus` and its rate as `ifHighSpeed`, in millions of bits
per second, and RFC 3635 reports the duplex as `dot3StatsDuplexStatus`, with an unknown value. The
documentation finds each type under these names as aliases.

## BUGS

- A type cannot tell a driver's wrong decode from a right one. `Up::new` takes whatever speed and
  duplex the driver passes, so the proofs here say only that the report keeps what the driver put in.
- `Duplex` has no variant for a duplex that is neither half nor full. The Ethernet standard of the
  Institute of Electrical and Electronics Engineers (IEEE), 802.3, defines none, and
  the enum is `#[non_exhaustive]` so that one could join it.

## How it differs from other crates

Read from each crate's source on crates.io, at the newest version published.

- [`ieee802_3_miim`](https://crates.io/crates/ieee802_3_miim) 0.10.0 decodes the registers of a PHY
  over the management interface, and reports `LinkState { speed, duplex }` with public fields. Its
  `LinkSpeed` is a closed enum of three rates (10, 100 and 1000 megabits per second), with no unknown speed and no
  rate above a gigabit.
- [`embassy-net-driver`](https://crates.io/crates/embassy-net-driver) 0.2.0 defines the driver trait
  of the Embassy network stack, whose `link_state` answers `LinkState::Down` or `LinkState::Up`,
  with no speed and no duplex.
- [`smoltcp`](https://crates.io/crates/smoltcp) 0.14.0 has no link state type in its device
  interface; its physical layer module names the medium, not the state of the link.

This crate is the report alone, with no register decoding and no stack. It carries any rate a
`u32` can hold, lets a driver say that it does not know the speed or the duplex, and keeps its
fields private so that it can grow. A PHY decoder like `ieee802_3_miim` could answer in these types.

Each claim above describes the version it names. [`docs/compared-crates.toml`](docs/compared-crates.toml)
records the date of each reading; a weekly check opens an issue when one of these crates releases a
newer version.

## Minimum Rust version

1.85. To check it, install that toolchain and its bare-metal target, then test and build with it:

```sh
rustup toolchain install 1.85 --profile minimal --target x86_64-unknown-none
cargo +1.85 test
cargo +1.85 build --lib --target x86_64-unknown-none
```

## License

Licensed under either of the MIT license ([LICENSE-MIT](LICENSE-MIT)) or the Apache License,
Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), at your option.
