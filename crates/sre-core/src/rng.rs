//! The game's random number generator (`docs/DESIGN.md`, "Randomness").
//!
//! PCG32 (pcg-random.org, `pcg32_random_r`): deterministic and seedable, with
//! the same results on every platform. It is not a replica of Borland's
//! `rand()`, so turns cannot be replayed against the original. One generator
//! is passed explicitly to the rules; there is no global one.

/// Everything needed to resume a generator, saved bit for bit in the galaxy
/// database.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RngState {
    pub state: u64,
    pub increment: u64,
}

#[derive(Debug, Clone)]
pub struct Rng {
    current: RngState,
}

const MULTIPLIER: u64 = 6_364_136_223_846_793_005;

impl Rng {
    /// `pcg32_srandom_r`: the stream selects the increment, the seed the
    /// starting point.
    pub fn new(seed: u64, stream: u64) -> Self {
        let mut rng = Rng {
            current: RngState {
                state: 0,
                increment: (stream << 1) | 1,
            },
        };
        rng.next_u32();
        rng.current.state = rng.current.state.wrapping_add(seed);
        rng.next_u32();
        rng
    }

    pub fn from_state(saved: RngState) -> Self {
        Rng { current: saved }
    }

    pub fn state(&self) -> RngState {
        self.current
    }

    /// The next 32 random bits.
    pub fn next_u32(&mut self) -> u32 {
        let old = self.current.state;
        self.current.state = old
            .wrapping_mul(MULTIPLIER)
            .wrapping_add(self.current.increment);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rotation = (old >> 59) as u32;
        xorshifted.rotate_right(rotation)
    }

    /// A uniform value in `0..bound`, without modulo bias; 0 when `bound` is 0.
    pub fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        // Reject the low values that would make some results more likely.
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let value = self.next_u32();
            if value >= threshold {
                return value % bound;
            }
        }
    }

    /// The documents' `rnd(k)`: a value in `0..k` where the original computed
    /// `rand() * k / 32768`. 0 when `k <= 0`.
    pub fn rnd(&mut self, k: i32) -> i32 {
        if k <= 0 {
            return 0;
        }
        self.below(k as u32) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_pcg32_reference_output() {
        // pcg32-demo of the PCG reference library: seed 42, stream 54.
        let mut rng = Rng::new(42, 54);
        let first: Vec<u32> = (0..6).map(|_| rng.next_u32()).collect();
        assert_eq!(
            first,
            [
                0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e
            ]
        );
    }

    #[test]
    fn resumes_from_a_saved_state() {
        let mut rng = Rng::new(7, 1);
        rng.next_u32();
        let mut copy = Rng::from_state(rng.state());
        assert_eq!(rng.next_u32(), copy.next_u32());
        assert_eq!(rng.state(), copy.state());
    }

    #[test]
    fn rnd_stays_in_range() {
        let mut rng = Rng::new(1, 1);
        for k in [1, 2, 10, 16, 100, 1000] {
            for _ in 0..1000 {
                assert!((0..k).contains(&rng.rnd(k)));
            }
        }
        assert_eq!(rng.rnd(0), 0);
        assert_eq!(rng.rnd(-5), 0);
    }
}
