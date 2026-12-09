# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.1.0-pre.1

- First version: `Link` (`Down` or `Up`), `Up` with its speed and duplex behind `const fn`
  accessors, `MegabitsPerSecond` over `u32`, and `Duplex` (`Half` or `Full`). An unknown speed or
  duplex is `None`. `Link` and `Duplex` are `#[non_exhaustive]`, and `kani::Arbitrary` comes under
  `cfg(kani)`.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
