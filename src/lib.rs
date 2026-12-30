//! Whether an Ethernet link is up, and at what speed and duplex: the one report every Ethernet
//! driver gives.
//!
//! A network driver learns the state of its link from its hardware. A driver with a physical (PHY)
//! layer device decodes the PHY's registers; a driver whose media access controller (MAC) holds the
//! resolved speed reads that register instead; a paravirtual driver reads what the host tells it.
//! Each then reports the same thing: the link is down, or it is up at some speed and duplex. This
//! crate is that report, as four types:
//!
//! - [`Link`]: down, or up with an [`Up`].
//! - [`Up`]: a link that carries frames, with its speed and its duplex, each of which a driver may
//!   not know.
//! - [`MegabitsPerSecond`]: a rate, over a `u32`.
//! - [`Duplex`]: half or full.
//!
//! The crate is `no_std`, has no dependency and contains no `unsafe` code.
//!

//! # Examples
//!
//! A driver whose MAC reports the resolved speed and duplex in a status word maps it onto [`Link`]:
//!
//! ```
//! use ethernet_link_state::{Duplex, Link, MegabitsPerSecond, Up};
//!
//! /// A made-up status word: bit 1 is link up, bit 0 full duplex, bits 3 and 2 the speed.
//! fn link_from_status(status: u32) -> Link {
//!     if status & 0b10 == 0 {
//!         return Link::Down;
//!     }
//!     let speed = match (status >> 2) & 0b11 {
//!         0 => Some(MegabitsPerSecond::new(10)),
//!         1 => Some(MegabitsPerSecond::new(100)),
//!         2 => Some(MegabitsPerSecond::new(1000)),
//!         // A value the driver cannot name: the link is up and its speed unknown.
//!         _ => None,
//!     };
//!     let duplex = if status & 0b1 == 0 { Duplex::Half } else { Duplex::Full };
//!     Link::Up(Up::new(speed, Some(duplex)))
//! }
//!
//! let link = link_from_status(0b1011);
//! let Link::Up(up) = link else { panic!("the link is up") };
//! assert_eq!(up.speed(), Some(MegabitsPerSecond::new(1000)));
//! assert_eq!(up.duplex(), Some(Duplex::Full));
//! assert_eq!(link_from_status(0b0001), Link::Down);
//! ```

//! A reader of the report matches it. [`Link`] is `#[non_exhaustive]`, so a match outside this
//! crate has an arm for states a later version adds:
//!
//! ```
//! use ethernet_link_state::{Link, MegabitsPerSecond, Up};
//!
//! fn describe(link: Link) -> &'static str {
//!     match link {
//!         Link::Down => "no carrier",
//!         Link::Up(up) if up.speed() >= Some(MegabitsPerSecond::new(1000)) => "gigabit or faster",
//!         Link::Up(_) => "up",
//!         _ => "unknown to this reader",
//!     }
//! }
//!
//! assert_eq!(describe(Link::Down), "no carrier");
//! assert_eq!(describe(Link::Up(Up::new(None, None))), "up");
//! ```
//!

//! # Unknown is `None`
//!
//! A driver does not always know the speed or the duplex of a link that is up. A paravirtual
//! device may state neither; a PHY may report a rate the driver has no name for; a fiber PHY may
//! resolve no duplex. [`Up`] then holds [`None`] for what the driver does not know, and the report
//! stays true. The management information bases agree: in Request for Comments (RFC) 3635,
//! `dot3StatsDuplexStatus` has an `unknown` value beside `halfDuplex` and `fullDuplex`.
//!
//! [`Link`] has no "unknown" state of its own. A driver that has not looked at its link says so in
//! its own type, and a read that fails returns the driver's own error.
//!

//! # Prior art
//!
//! OpenBSD keeps the same vocabulary apart from its PHY drivers. Its `sys/net/if.h` holds the link
//! state an interface reports (`LINK_STATE_DOWN`, `LINK_STATE_UP`, `LINK_STATE_HALF_DUPLEX`,
//! `LINK_STATE_FULL_DUPLEX`) and the rate as a number, `ifi_baudrate`, in bits per second. Its
//! `sys/net/if_media.h` names the duplex as the media options `IFM_FDX` and `IFM_HDX`, and its
//! `sys/dev/mii/ukphy_subr.c`, in `ukphy_status`, decodes a PHY's registers into those words.
//! FreeBSD's `sys/net/if.h` has the down and up states without the duplex ones. RFC 2863 reports
//! an interface's state as `ifOperStatus` and its rate as `ifHighSpeed`, in units of 1,000,000 bits
//! per second, the unit of [`MegabitsPerSecond`].
//!
//! The doc aliases on each item carry these names, so a search for `IFM_FDX` or `ifHighSpeed` finds
//! the item that holds the same idea.

#![no_std]

/// The state of an Ethernet link: down, or up with its speed and duplex.
///
/// [`Link::Up`] means frames can flow, and [`Link::Down`] means they cannot. A link whose
/// autonegotiation has not finished, or finished with no ability both ends share, is down.
///
/// The enum is `#[non_exhaustive]`, so that a later interface state, such as RFC 2863's testing or
/// dormant, can join it without breaking a caller.
///
/// # Examples
///
/// A driver reports a link that is up at 1000 megabits per second, full duplex, and a reader
/// matches it. `Link` is `#[non_exhaustive]`, so a match outside this crate has an arm for states
/// a later version adds.
///
/// ```
/// use ethernet_link_state::{Duplex, Link, MegabitsPerSecond, Up};
///
/// let link = Link::Up(Up::new(Some(MegabitsPerSecond::new(1000)), Some(Duplex::Full)));
/// match link {
///     Link::Down => unreachable!("the link is up"),
///     Link::Up(up) => assert_eq!(up.speed(), Some(MegabitsPerSecond::new(1000))),
///     _ => {}
/// }
/// ```
#[doc(alias = "link_state")]
#[doc(alias = "ifi_link_state")]
#[doc(alias = "ifOperStatus")]
#[doc(alias = "ifmedia")]
#[doc(alias = "ukphy_status")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Link {
    /// No frame can flow: no carrier, or a link still negotiating.
    #[doc(alias = "LINK_STATE_DOWN")]
    Down,
    /// Frames can flow, at the speed and duplex the [`Up`] holds.
    #[doc(alias = "LINK_STATE_UP")]
    #[doc(alias = "IFM_ACTIVE")]
    Up(Up),
}

/// A link that carries frames: its speed and its duplex, each [`None`] when the driver does not
/// know it.
///
/// The fields are private, and [`Up::new`] with the accessors [`speed`](Up::speed) and
/// [`duplex`](Up::duplex) are the way in and out, so that a later version can add an accessor (flow
/// control, say) without breaking a caller.
///
/// ```
/// use ethernet_link_state::{Duplex, MegabitsPerSecond, Up};
///
/// let up = Up::new(Some(MegabitsPerSecond::new(2500)), Some(Duplex::Full));
/// assert_eq!(up.speed().map(MegabitsPerSecond::get), Some(2500));
/// assert_eq!(up.duplex(), Some(Duplex::Full));
///
/// // A paravirtual device that states neither.
/// let unknown = Up::new(None, None);
/// assert_eq!(unknown.speed(), None);
/// assert_eq!(unknown.duplex(), None);
/// ```
#[doc(alias = "IFM_ACTIVE")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Up {
    speed: Option<MegabitsPerSecond>,
    duplex: Option<Duplex>,
}

impl Up {
    /// A link that is up at `speed` and `duplex`, either of which may be [`None`] for unknown.
    ///
    /// # Examples
    ///
    /// A driver that knows the speed and duplex builds an `Up`; either may be `None` when the
    /// driver does not know it.
    ///
    /// ```
    /// use ethernet_link_state::{Duplex, MegabitsPerSecond, Up};
    ///
    /// let known = Up::new(Some(MegabitsPerSecond::new(100)), Some(Duplex::Half));
    /// assert_eq!(known.speed(), Some(MegabitsPerSecond::new(100)));
    /// assert_eq!(known.duplex(), Some(Duplex::Half));
    ///
    /// let unknown = Up::new(None, None);
    /// assert_eq!(unknown.speed(), None);
    /// assert_eq!(unknown.duplex(), None);
    /// ```
    #[must_use]
    pub const fn new(speed: Option<MegabitsPerSecond>, duplex: Option<Duplex>) -> Up {
        Up { speed, duplex }
    }

    /// The speed of the link, or [`None`] when the driver does not know it.
    ///
    /// # Examples
    ///
    /// A reader asks the speed and treats `None` as unknown. Rates order by their numbers, so a
    /// threshold asks for a gigabit or faster. `None` orders below every rate, so a check for a
    /// slower link also matches an unknown speed.
    ///
    /// ```
    /// use ethernet_link_state::{MegabitsPerSecond, Up};
    ///
    /// let up = Up::new(Some(MegabitsPerSecond::new(2500)), None);
    /// assert_eq!(up.speed(), Some(MegabitsPerSecond::new(2500)));
    /// assert!(up.speed() >= Some(MegabitsPerSecond::new(1000)));
    ///
    /// let unknown = Up::new(None, None);
    /// assert_eq!(unknown.speed(), None);
    /// assert!(unknown.speed() < Some(MegabitsPerSecond::new(1000)));
    /// ```
    #[doc(alias = "ifi_baudrate")]
    #[doc(alias = "ifHighSpeed")]
    #[must_use]
    pub const fn speed(self) -> Option<MegabitsPerSecond> {
        self.speed
    }

    /// The duplex of the link, or [`None`] when the driver does not know it.
    ///
    /// # Examples
    ///
    /// A reader asks the duplex and treats `None` as unknown.
    ///
    /// ```
    /// use ethernet_link_state::{Duplex, Up};
    ///
    /// let full = Up::new(None, Some(Duplex::Full));
    /// assert_eq!(full.duplex(), Some(Duplex::Full));
    ///
    /// let unknown = Up::new(None, None);
    /// assert_eq!(unknown.duplex(), None);
    /// ```
    #[doc(alias = "dot3StatsDuplexStatus")]
    #[must_use]
    pub const fn duplex(self) -> Option<Duplex> {
        self.duplex
    }
}

/// A rate in megabits per second, 1,000,000 bits per second each.
///
/// Every `u32` is a rate, so [`new`](MegabitsPerSecond::new) checks nothing, and a new rate never
/// needs a new version of this crate. Zero is a rate too: a driver that reads a stated 0 reports
/// `Some(MegabitsPerSecond::new(0))`, and [`None`] for no speed or an unknown one. A virtio driver
/// maps 0x80000000 through 0xffffffff to [`None`] and every value up to 0x7fffffff to `Some`.
///
/// Ordering follows the number, so `Some(rate) >= Some(MegabitsPerSecond::new(1000))` asks whether
/// a link runs at a gigabit or faster.
///
/// ```
/// use ethernet_link_state::MegabitsPerSecond;
///
/// let gigabit = MegabitsPerSecond::new(1000);
/// assert_eq!(gigabit.get(), 1000);
/// assert!(MegabitsPerSecond::new(2500) > gigabit);
/// ```
#[doc(alias = "ifHighSpeed")]
#[doc(alias = "ifi_baudrate")]
#[doc(alias = "IF_Mbps")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MegabitsPerSecond(u32);

impl MegabitsPerSecond {
    /// The rate of `megabits_per_second`, unchecked, since every value is a rate.
    ///
    /// # Examples
    ///
    /// Every `u32` is a rate, so the constructor checks nothing, and a rate orders by its number.
    ///
    /// ```
    /// use ethernet_link_state::MegabitsPerSecond;
    ///
    /// let zero = MegabitsPerSecond::new(0);
    /// let gigabit = MegabitsPerSecond::new(1000);
    /// let faster = MegabitsPerSecond::new(2500);
    ///
    /// assert_eq!(zero.get(), 0);
    /// assert!(gigabit < faster);
    /// assert!(faster >= MegabitsPerSecond::new(1000));
    /// ```
    #[must_use]
    pub const fn new(megabits_per_second: u32) -> MegabitsPerSecond {
        MegabitsPerSecond(megabits_per_second)
    }

    /// The rate as a number of megabits per second.
    ///
    /// # Examples
    ///
    /// The number comes back as it went in, zero included.
    ///
    /// ```
    /// use ethernet_link_state::MegabitsPerSecond;
    ///
    /// let rate = MegabitsPerSecond::new(2500);
    /// assert_eq!(rate.get(), 2500);
    /// assert_eq!(MegabitsPerSecond::new(0).get(), 0);
    /// ```
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Whether both ends of a link send at once (full) or take turns (half).
///
/// The Ethernet standard of the Institute of Electrical and Electronics Engineers (IEEE), 802.3,
/// defines only these two. An unknown duplex is [`None`] in [`Up::duplex`], not a third
/// variant. The enum is `#[non_exhaustive]` all the same, so a later version can relax it without
/// breaking a caller.
///
/// # Examples
///
/// A driver reports full duplex, and a reader matches the duplex. `Duplex` is `#[non_exhaustive]`,
/// so a match outside this crate has an arm for variants a later version adds.
///
/// ```
/// use ethernet_link_state::{Duplex, Up};
///
/// let up = Up::new(None, Some(Duplex::Full));
/// assert_eq!(up.duplex(), Some(Duplex::Full));
/// match Duplex::Full {
///     Duplex::Half => unreachable!("the duplex is full"),
///     Duplex::Full => {}
///     _ => {}
/// }
/// ```
#[doc(alias = "dot3StatsDuplexStatus")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Duplex {
    /// One end sends at a time, and a collision is possible.
    #[doc(alias = "IFM_HDX")]
    #[doc(alias = "LINK_STATE_HALF_DUPLEX")]
    #[doc(alias = "halfDuplex")]
    Half,
    /// Both ends send at once.
    #[doc(alias = "IFM_FDX")]
    #[doc(alias = "LINK_STATE_FULL_DUPLEX")]
    #[doc(alias = "fullDuplex")]
    Full,
}

/// `kani::Arbitrary` for the four types, so that a harness in another crate, such as a proof of a
/// register decode, can write `kani::any::<Link>()`.
///
/// Compiled only under `cfg(kani)`. Kani supplies the `kani` crate, so this adds no dependency.
#[cfg(kani)]
mod arbitrary {
    use super::{Duplex, Link, MegabitsPerSecond, Up};

    impl kani::Arbitrary for MegabitsPerSecond {
        fn any() -> Self {
            MegabitsPerSecond(kani::any())
        }
    }

    impl kani::Arbitrary for Duplex {
        fn any() -> Self {
            if kani::any() {
                Duplex::Full
            } else {
                Duplex::Half
            }
        }
    }

    impl kani::Arbitrary for Up {
        fn any() -> Self {
            Up {
                speed: kani::any(),
                duplex: kani::any(),
            }
        }
    }

    impl kani::Arbitrary for Link {
        fn any() -> Self {
            if kani::any() {
                Link::Up(kani::any())
            } else {
                Link::Down
            }
        }
    }
}

/// The proofs, for `cargo kani`. Each takes every value its types can hold. Behind `#[cfg(kani)]`,
/// so only `cargo kani` compiles it.
#[cfg(kani)]
mod verification {
    use super::*;

    /// Falsification: replayable `falsifications/verification.up_hands_back_what_it_was_built_from.patch`
    ///
    /// Any speed, zero included, and any duplex, unknown included, come back out of an [`Up`]
    /// exactly as they went in.
    #[kani::proof]
    fn up_hands_back_what_it_was_built_from() {
        let speed: Option<MegabitsPerSecond> = kani::any();
        let duplex: Option<Duplex> = kani::any();
        let up = Up::new(speed, duplex);
        assert!(up.speed() == speed);
        assert!(up.duplex() == duplex);
    }

    /// Falsification: replayable `falsifications/verification.megabits_per_second_keeps_every_value_and_its_order.patch`
    ///
    /// Every `u32` comes back out of a [`MegabitsPerSecond`] unchanged, and two rates compare as
    /// their numbers do.
    #[kani::proof]
    fn megabits_per_second_keeps_every_value_and_its_order() {
        let first: u32 = kani::any();
        let second: u32 = kani::any();
        assert!(MegabitsPerSecond::new(first).get() == first);
        assert!(
            MegabitsPerSecond::new(first).cmp(&MegabitsPerSecond::new(second))
                == first.cmp(&second)
        );
    }
}

#[cfg(test)]
mod tests;

/// Runs the README's examples as doc tests, so the README cannot drift from the code.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
