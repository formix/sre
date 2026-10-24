//! One empire (`docs/formats/empire.md`); field comments give the original
//! offsets in the 764-byte Empire record.

use crate::MAX_EMPIRES;
use crate::galaxy::GalaxySettings;
use crate::planets::{PlanetGroup, PlanetType, Planets};
use crate::treaty::{Treaty, TreatyKind};

/// Supply-planet production shares, % (`+0x297..+0x29C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupplyAllocation {
    pub soldiers: i8,
    pub fighters: i8,
    pub defense_stations: i8,
    pub heavy_cruisers: i8,
    pub carriers: i8,
    pub generals: i8,
}

impl Default for SupplyAllocation {
    fn default() -> Self {
        SupplyAllocation {
            soldiers: 20,
            fighters: 20,
            defense_stations: 20,
            heavy_cruisers: 20,
            carriers: 10,
            generals: 10,
        }
    }
}

/// What earlier turn steps leave for later ones (Empire `+0x1C4..+0x226`).
/// Cleared at the start of every turn (observed in issue #10).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnState {
    /// `+0x1C4` bit 0: planets left unpaid; the civil war step runs `civil_war_plan`.
    pub planned_civil_war: bool,
    /// `+0x1C4` bit 1: people left hungry; riots in the civil war step.
    pub insurgents: bool,
    /// `+0x1C4` bit 3: the military was underpaid or underfed.
    pub army_shortfall: bool,
    /// `+0x1C5`: army effectiveness change, <= 0.
    pub effectiveness_change: i8,
    /// `+0x1C6`: army effectiveness after the payment; < 0 = desertions.
    pub effectiveness_after_pay: i8,
    /// `+0x1C7`: planets of each type to lose in the planned civil war.
    pub civil_war_plan: [i32; PlanetType::COUNT],
    /// `+0x223`: people left hungry this turn.
    pub insurgent_strength: i32,
    // RE-CHECK(field): Empire +0x192, read as the planets bought this turn
    // (checked against Galaxy +0x38E) [orig 61a6:091b]
    pub planets_bought: i32,
}

/// The last turn step completed (the original's `+0x1BA`). The game is
/// saved after each one, and a turn broken off resumes after it
/// ("Continuing previously interrupted turn...", `turn.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum TurnStep {
    /// No turn under way.
    #[default]
    None,
    /// Steps 1..10: the start of the turn and production are done; the
    /// bill comes next.
    Produced,
    /// Step 11: the bill is paid; the food market and feeding come next.
    BillPaid,
    /// Step 12: people and army are fed; Government Spending comes next.
    Fed,
    /// Step 16: spending is done; the end of the turn comes next.
    Spent,
}

/// The bits of [`Empire::weapons`] (`+0x227`).
pub mod weapon {
    pub const NUCLEAR_BOMB: u8 = 1;
    pub const CHEMICALS: u8 = 2;
    pub const PSIONIC_BOMB: u8 = 4;
    /// The mothership carries 100,000 fighters into battle.
    pub const MOTHERSHIP: u8 = 8;
}

/// The bonds an empire offers to the others (`+0x2A3..+0x2D1`,
/// `docs/game/bank.md`). A price of 0 = not offering.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BondOffer {
    /// `+0x2A3`: the bonds' name, plural ("Gregorious Victory Bonds").
    pub name: String,
    /// `+0x2C3`: bonds sold and not yet paid back.
    pub outstanding: i16,
    /// `+0x2C5`: at most this many outstanding, 1..1000.
    pub max_outstanding: i16,
    /// `+0x2C7`
    pub price: i32,
    /// `+0x2CB`: paid at maturity.
    pub payout: i32,
    /// `+0x2CF`: real hours before maturity.
    pub hours: i16,
    /// `+0x2D1`: the buyer's turns before maturity.
    pub turns: i16,
}

/// Military units counted together, e.g. the losses of a civil war.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Military {
    pub soldiers: i32,
    pub fighters: i32,
    pub defense_stations: i32,
    pub heavy_cruisers: i32,
    pub generals: i32,
    pub carriers: i32,
    pub light_cruisers: i32,
}

impl TurnStep {
    pub const ALL: [TurnStep; 5] = [
        TurnStep::None,
        TurnStep::Produced,
        TurnStep::BillPaid,
        TurnStep::Fed,
        TurnStep::Spent,
    ];

    /// A stable number for storage.
    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<TurnStep> {
        TurnStep::ALL.get(usize::from(code)).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Empire {
    /// `+0x000`: the slot, 0..24; other empires' treaties are indexed by it.
    pub number: usize,
    /// `+0x002`
    pub name: String,
    /// The Linux login that plays it (the original's BBS user, `PLAYER.II`).
    pub owner: String,
    /// `+0x024`, seconds since the epoch.
    pub created: i64,
    /// `+0x028`
    pub last_played: i64,

    /// `+0x02C`
    pub planets: Planets,
    /// `+0x0EC`: this empire's entry for each other empire, by slot.
    pub treaties: [Treaty; MAX_EMPIRES],

    /// `+0x154`
    pub soldiers: i32,
    /// `+0x158`
    pub fighters: i32,
    /// `+0x15C`
    pub defense_stations: i32,
    /// `+0x160`
    pub heavy_cruisers: i32,
    /// `+0x164`
    pub carriers: i32,
    /// `+0x168`
    pub generals: i32,
    /// `+0x2F0`: built by research planets.
    pub light_cruisers: i32,
    /// `+0x22B`
    pub agents: i32,
    /// `+0x16C`: value of own goods travelling in trade deals.
    pub goods_in_transit: i32,
    /// `+0x227`: weapons owned ([`weapon`] bits).
    pub weapons: u8,
    /// `+0x229`: attacks made this maintenance interval.
    pub attacks: i16,
    /// `+0x2D3`, by slot: messages of this empire the other empire's
    /// planted spies will still intercept ("Intercept Messages").
    pub intercepts: [u8; MAX_EMPIRES],
    /// `+0x243` (the Bribe set of the covert history `+0x22F`), bit per
    /// slot: the empires where this empire holds a bribed agent.
    pub bribed: u32,
    /// `+0x22F..+0x24B`, by operation (`covert::Operation` order), bit per
    /// slot: the empires a limited operation was done to
    /// (`covert::Operation::limit`).
    pub covert_done: [u32; 9],
    /// `+0x2EC`: when the empire last read the New News.
    pub last_news: i64,

    /// `+0x170`, %, 0..100
    pub army_effectiveness: i8,
    /// `+0x171`, % completed, 0..100
    pub command_ship: i8,
    /// `+0x174`
    pub score: i32,
    /// `+0x178`: tournament points, earned by the day's Masters.
    pub tournament_points: i32,
    /// `+0x172`: Super Daily Lottery tickets bought today.
    pub lottery_tickets: i32,
    /// `+0x17C`
    pub money: i32,
    /// `+0x184`, millions
    pub population: i32,
    /// `+0x188`, exatons
    pub pollution: i32,
    /// `+0x18C`, megatons
    pub food: i32,
    /// `+0x190`: violence (unrest) level, 0..7; the documents' `state`.
    pub violence: i16,
    /// `+0x194`; < 0 while under protection.
    pub turn: i16,
    /// `+0x196`: turns used in this maintenance interval.
    pub turns_used: i16,
    /// `+0x198`
    pub turns_per_interval: i16,
    /// `+0x19A`: turn at which the next Coordinator allowance is due.
    pub next_allowance: i16,
    /// `+0x19C`; < 0 = loan.
    pub bank: i32,
    /// `+0x1A4`: loan payment due per year.
    pub loan_payment: i32,
    /// `+0x1AA`, %
    pub tax_rate: i8,
    /// `+0x1AD`, %
    pub draft_rate: i8,
    /// `+0x1B0`: the Galactic Coordinator's favor.
    pub coordinator_favor: i32,
    /// `+0x1B4`: income per planet after expenses.
    pub efficiency: i32,
    /// `+0x1BC`: the last turn's income / 1000.
    pub taxable_income: i32,
    /// `+0x293`, at most 100,000
    pub research: i32,
    /// `+0x297`
    pub supply: SupplyAllocation,
    /// `+0x2A1`
    pub inactive_days_left: i16,
    pub bonds: BondOffer,

    /// `+0x1BA`
    pub turn_step: TurnStep,
    pub turn_state: TurnState,
}

impl Empire {
    /// A new empire, or a free slot (`48cb:0254`, verified on all 25 slots
    /// of a reset sample).
    pub fn new(number: usize, settings: &GalaxySettings, now: i64) -> Empire {
        let mut planets = Planets::default();
        for (planet_type, count, base, current) in [
            (PlanetType::Petroleum, 0, 1900, 1900),
            (PlanetType::Education, 3, 17, 39),
            (PlanetType::Tourism, 9, 2650, 3100),
            (PlanetType::Food, 1, 46, 53),
            (PlanetType::Research, 1, 9, 11),
            (PlanetType::Ore, 9, 2200, 2500),
            (PlanetType::Government, 1, 2, 3),
            (PlanetType::Urban, 3, 200, 210),
            (PlanetType::Supply, 0, 11, 15),
            (PlanetType::AntiPollution, 0, 10, 10),
        ] {
            planets[planet_type] = PlanetGroup {
                count,
                base_production: base,
                current_production: current,
            };
        }
        Empire {
            number,
            name: String::new(),
            owner: String::new(),
            created: now,
            last_played: now,
            planets,
            treaties: [Treaty::default(); MAX_EMPIRES],
            soldiers: 0,
            fighters: 0,
            defense_stations: 0,
            heavy_cruisers: 0,
            carriers: 0,
            generals: 0,
            light_cruisers: 0,
            agents: 0,
            goods_in_transit: 0,
            weapons: 0,
            attacks: 0,
            intercepts: [0; MAX_EMPIRES],
            bribed: 0,
            covert_done: [0; 9],
            last_news: 0,
            army_effectiveness: 100,
            command_ship: 0,
            score: 0,
            tournament_points: 0,
            lottery_tickets: 0,
            money: 10_000,
            population: 40,
            pollution: 0,
            food: 0,
            violence: 0,
            turn: -settings.protection_turns,
            turns_used: 0,
            turns_per_interval: settings.turns_per_interval,
            next_allowance: -settings.protection_turns,
            bank: 0,
            loan_payment: 0,
            tax_rate: 23,
            draft_rate: 5,
            coordinator_favor: 0,
            efficiency: 0,
            taxable_income: 0,
            research: 0,
            supply: SupplyAllocation::default(),
            inactive_days_left: 4,
            bonds: BondOffer::default(),
            turn_step: TurnStep::None,
            turn_state: TurnState::default(),
        }
    }

    /// Soldiers, fighters, defense stations, heavy cruisers, generals,
    /// carriers and light cruisers each lose `percent` % of their number,
    /// rounded down (`44e1:04f2`, verified: 106 heavy cruisers at 4 % lose 4).
    pub fn lose_military(&mut self, percent: i32) -> Military {
        let lose = |units: &mut i32| {
            let lost = *units * percent / 100;
            *units -= lost;
            lost
        };
        Military {
            soldiers: lose(&mut self.soldiers),
            fighters: lose(&mut self.fighters),
            defense_stations: lose(&mut self.defense_stations),
            heavy_cruisers: lose(&mut self.heavy_cruisers),
            generals: lose(&mut self.generals),
            carriers: lose(&mut self.carriers),
            light_cruisers: lose(&mut self.light_cruisers),
        }
    }

    /// Violence level + 1, at most 7 (`1c59:0009`).
    pub fn violence_up(&mut self) {
        self.violence = (self.violence + 1).min(7);
    }

    /// Net worth (`1c59:028b`, verified: 3900 on the turn-5 sample). All
    /// arithmetic is 32-bit; divisions truncate toward zero.
    pub fn net_worth(&self) -> i32 {
        let mut worth: i32 = 0;
        for treaty in &self.treaties {
            if treaty.kind != TreatyKind::NoRelations {
                worth += (i32::from(treaty.days_left) + 5) / 3;
                if !matches!(
                    treaty.kind,
                    TreatyKind::NeutralityPeace | TreatyKind::FreeTrade
                ) {
                    worth += 1;
                }
            }
        }
        worth += self.planets.total() * (10 - i32::from(self.violence));
        worth += self.money / 100_000;
        worth += self.agents * 7;
        worth += self.soldiers + self.fighters;
        worth += self.heavy_cruisers * 3 + self.light_cruisers * 3;
        worth += self.defense_stations * 2;
        worth += self.carriers * 3 + self.generals * 2;
        worth += self.population / (i32::from(self.tax_rate) + 10);
        worth += i32::from(self.command_ship);
        worth += self.bank / 110_000 - self.pollution;
        worth += self.goods_in_transit / 2;
        worth.max(0)
    }

    /// Turn step 23 (`48cb:26b0`, verified on `turn5` → `turn6`).
    pub fn update_score(&mut self) {
        self.score -= self.score / 19;
        self.score += self.planets.total() / 6 + self.population / (i32::from(self.tax_rate) + 10);
    }

    /// Turn step 2 (`48cb:2488`, `buysell.md`): a started command ship
    /// builds itself.
    pub fn build_command_ship(&mut self) {
        let ship = self.command_ship;
        if ship > 0 {
            let step = if ship < 90 {
                5
            } else if ship < 95 {
                3
            } else {
                1
            };
            self.command_ship = (ship + step).clamp(0, 100);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;

    #[test]
    fn a_new_empire_has_the_starting_values() {
        let empire = Empire::new(3, &GalaxySettings::default(), 1_000);
        assert_eq!(empire.planets.total(), 27);
        assert_eq!(empire.money, 10_000);
        assert_eq!(empire.population, 40);
        assert_eq!(empire.turn, -20);
        assert_eq!(empire.next_allowance, -20);
        assert_eq!(empire.turns_per_interval, 5);
        assert_eq!(empire.army_effectiveness, 100);
        assert_eq!(empire.created, 1_000);
        assert_eq!(empire.planets[PlanetType::Tourism].current_production, 3100);
    }

    #[test]
    fn protection_follows_the_galaxy_settings() {
        let settings = GalaxySettings {
            protection_turns: 12,
            turns_per_interval: 8,
            ..GalaxySettings::default()
        };
        let empire = Empire::new(0, &settings, 0);
        assert_eq!(empire.turn, -12);
        assert_eq!(empire.next_allowance, -12);
        assert_eq!(empire.turns_per_interval, 8);
    }

    #[test]
    fn net_worth_matches_the_score_file() {
        assert_eq!(samples::turn5().net_worth(), 3900);
    }

    #[test]
    fn net_worth_counts_treaties() {
        let mut empire = samples::turn5();
        empire.treaties[1] = Treaty {
            days_left: 14,
            kind: TreatyKind::Custom,
            ..Treaty::default()
        };
        empire.treaties[2] = Treaty {
            days_left: 4,
            kind: TreatyKind::FreeTrade,
            ..Treaty::default()
        };
        // (14 + 5) / 3 + 1 and (4 + 5) / 3
        assert_eq!(empire.net_worth(), 3900 + 7 + 3);
    }

    #[test]
    fn net_worth_is_never_negative() {
        let mut empire = samples::turn5();
        empire.pollution = 1_000_000;
        assert_eq!(empire.net_worth(), 0);
    }

    #[test]
    fn score_matches_the_next_turn() {
        // turn5 + 57 supply planets bought (3 points each), then the turn's
        // population growth to 1268 (turn6).
        let mut empire = samples::turn5();
        empire.score += 57 * 3;
        empire.planets[PlanetType::Supply].count += 57;
        empire.population = 1268;
        empire.update_score();
        assert_eq!(empire.score, 1304);
    }

    #[test]
    fn losing_military_rounds_down() {
        let mut empire = samples::turn5();
        empire.heavy_cruisers = 106;
        let lost = empire.lose_military(4);
        assert_eq!(lost.heavy_cruisers, 4);
        assert_eq!(empire.heavy_cruisers, 102);
        // 118, 89, 67, 7, 4, 41 at 4 %
        assert_eq!(
            (lost.soldiers, lost.fighters, lost.defense_stations),
            (4, 3, 2)
        );
        assert_eq!(
            (lost.generals, lost.carriers, lost.light_cruisers),
            (0, 0, 1)
        );
    }

    #[test]
    fn violence_stops_at_7() {
        let mut empire = samples::turn5();
        empire.violence = 6;
        empire.violence_up();
        empire.violence_up();
        assert_eq!(empire.violence, 7);
    }

    #[test]
    fn the_command_ship_builds_itself_once_started() {
        let mut empire = samples::turn5();
        empire.build_command_ship();
        assert_eq!(empire.command_ship, 0);
        for (before, after) in [(5, 10), (89, 94), (90, 93), (94, 97), (95, 96), (100, 100)] {
            empire.command_ship = before;
            empire.build_command_ship();
            assert_eq!(empire.command_ship, after, "from {before}");
        }
    }
}
