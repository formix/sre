//! The galaxy-wide state (`docs/formats/galaxy.md`).

/// The answers to the reset questions (`6923:0128`), with their defaults.
// RE-CHECK(field): the reset question defaults and ranges; 6923:0128 pushes
// three values per question and their order is not confirmed [orig 6923:0128]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalaxySettings {
    /// `+0x384`
    pub inflation: bool,
    /// `+0x39C`, 1..14
    pub days_per_interval: i16,
    /// `+0x39E`
    pub turns_per_interval: i16,
    /// `+0x3A0`: new empires start at minus this turn.
    pub protection_turns: i16,
    /// `+0x3B0`, per 1000 credits of income
    pub galactic_tax_rate: i16,
    /// `+0x38E`, -1 = unlimited
    pub planets_per_turn: i32,
    /// `+0x38C`: one planet regenerates every (this + 1) seconds.
    pub regeneration_seconds: i16,
}

impl Default for GalaxySettings {
    fn default() -> Self {
        GalaxySettings {
            inflation: true,
            days_per_interval: 1,
            turns_per_interval: 5,
            protection_turns: 20,
            galactic_tax_rate: 15,
            planets_per_turn: -1,
            regeneration_seconds: 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Galaxy {
    /// `+0x000`, as typed at reset.
    pub name: String,
    pub settings: GalaxySettings,

    /// Times are seconds since the epoch, 64-bit (no Y2K or 2038 window).
    /// `+0x044`: the reset time.
    pub started: i64,
    /// `+0x040`
    pub last_daily: i64,
    /// `+0x3BA`
    pub last_hourly: i64,
    /// `+0x048`
    pub last_regeneration: i64,

    /// `+0x388`, megatons for sale
    pub food_market: i32,
    /// `+0x392`, planets for sale
    pub planets_market: i32,
    /// `+0x3AC`
    pub coordinator_treasury: i32,
    /// `+0x3BE`, %
    pub interest_rate: i16,
}

impl Galaxy {
    /// A galaxy right after `sre reset`; the food and planets for sale are
    /// two more reset questions.
    pub fn new(
        name: String,
        settings: GalaxySettings,
        food_market: i32,
        planets_market: i32,
        now: i64,
    ) -> Galaxy {
        Galaxy {
            name,
            settings,
            started: now,
            last_daily: now,
            last_hourly: now,
            last_regeneration: now,
            food_market,
            planets_market,
            coordinator_treasury: 10_000,
            interest_rate: 3,
        }
    }
}
