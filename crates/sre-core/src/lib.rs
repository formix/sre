//! Game rules of Solar Realms Elite 0.994b, recovered from `SRE.EXE`.
//!
//! This crate holds the rules only: no files, no terminal, no clock. The
//! caller passes the time, the random number generator and the other empires
//! a rule needs. Each rule names the original function it was transcribed
//! from (`seg:off` in the Ghidra project of the flattened `SRE.EXE`) and the
//! document under `docs/game/` that describes it.
//!
//! Integers keep the widths of the original Borland 16-bit build
//! (`docs/DESIGN.md`, "Integer types"): `int` is `i16`, `long` is `i32`.

pub mod attack;
pub mod bank;
pub mod bonds;
pub mod civil_war;
pub mod coordinator;
pub mod covert;
pub mod diplomacy;
pub mod empire;
pub mod error;
pub mod events;
pub mod expenses;
pub mod food;
pub mod galaxy;
pub mod lottery;
pub mod maintenance;
pub mod masters;
pub mod message;
pub mod money;
pub mod news;
pub mod notice;
pub mod pirate;
pub mod planets;
pub mod population;
pub mod production;
pub mod rng;
pub mod spending;
pub mod trade;
pub mod treaty;
pub mod turn;

#[cfg(test)]
mod samples;

/// Empire slots in a galaxy (the original's `EMPIRE.II` holds 25 records).
pub const MAX_EMPIRES: usize = 25;

/// Two distinct elements of a slice, mutably (two empires of a rule).
pub fn pair_mut<T>(items: &mut [T], a: usize, b: usize) -> (&mut T, &mut T) {
    assert_ne!(a, b, "two different elements");
    if a < b {
        let (left, right) = items.split_at_mut(b);
        (&mut left[a], &mut right[0])
    } else {
        let (left, right) = items.split_at_mut(a);
        (&mut right[0], &mut left[b])
    }
}
