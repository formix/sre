//! One turn (`docs/game/turn.md`). The program runs the steps in order,
//! shows their reports and asks the player in between; these functions
//! apply the rules and record the step reached, so that a turn broken off
//! resumes where it stopped.
//!
//! ```text
//! start            steps 2, 3
//! (step 5: bonds::mature)
//! produce          step 8              -> TurnStep::Produced
//! pay_bill         step 11             -> TurnStep::BillPaid
//! (food market: food::buy / food::sell, any number of times)
//! feed             step 12             -> TurnStep::Fed
//! (Government Spending)
//! finish_spending  step 16             -> TurnStep::Spent
//! finish           steps 22..27        -> TurnStep::None, one more turn played
//! ```
//!
//! The steps not transcribed into the remake yet (events, covert
//! operations, trading, messages, attacks) will slot in between.

use crate::bank;
use crate::civil_war::{self, CivilWarReport};
use crate::coordinator;
use crate::empire::{Empire, Military, TurnState, TurnStep};
use crate::expenses::{self, Bill};
use crate::food::{self, Feeding};
use crate::galaxy::Galaxy;
use crate::population::{self, PopulationReport};
use crate::production::{self, ProductionReport};
use crate::rng::Rng;
use crate::treaty::TreatyKind;

/// Turns the empire may still play in this maintenance interval.
pub fn turns_left(empire: &Empire) -> i16 {
    (empire.turns_per_interval - empire.turns_used).max(0)
}

/// Before the first turn of a session (`1e7b:0f61`): the Coordinator's
/// allowance. Returns the credits received, if any.
pub fn start_session(empire: &mut Empire, galaxy: &mut Galaxy) -> Option<i32> {
    coordinator::pay_allowance(empire, galaxy)
}

fn advance(empire: &mut Empire, from: TurnStep, to: TurnStep) {
    assert_eq!(
        empire.turn_step, from,
        "turn step {to:?} needs {from:?} first"
    );
    empire.turn_step = to;
}

/// Steps 2 and 3: the command ship and bank interest. Nothing is recorded
/// before production: a turn broken off here starts over.
pub fn start(empire: &mut Empire, galaxy: &Galaxy) {
    assert_eq!(
        empire.turn_step,
        TurnStep::None,
        "a turn is already under way"
    );
    // The shortfalls of the previous turn do not carry over (issue #10).
    // RE-CHECK(flow): where the original clears them is not located; the
    // remake clears them at the start of each turn [orig 1e7b:0731]
    empire.turn_state = TurnState::default();
    // Step 13's clearing of the per-turn operation sets.
    crate::covert::clear_turn_limits(empire);
    empire.build_command_ship();
    bank::add_interest(empire, galaxy);
}

/// Step 8: production, after the investments of step 5
/// ([`crate::bonds::mature`]).
///
/// `others` are the galaxy's other existing empires; they set the
/// petroleum price, and those with a Free Trade Agreement pay trade taxes.
pub fn produce(empire: &mut Empire, others: &[&Empire], rng: &mut Rng) -> ProductionReport {
    advance(empire, TurnStep::None, TurnStep::Produced);
    let mut partners: Vec<&Empire> = others
        .iter()
        .copied()
        .filter(|other| {
            other.number != empire.number
                && !other.name.is_empty()
                && empire.treaties[other.number].kind == TreatyKind::FreeTrade
        })
        .collect();
    partners.sort_by_key(|other| other.number);
    let partner_populations: Vec<i32> = partners.iter().map(|p| p.population).collect();

    let price = production::oil_price(std::iter::once(&*empire).chain(others.iter().copied()));
    production::produce(empire, price, &partner_populations, rng)
}

/// Step 11: pays the bill (see [`expenses::bill`]).
pub fn pay_bill(empire: &mut Empire, galaxy: &mut Galaxy, bill: &Bill, paid: &Bill, rng: &mut Rng) {
    advance(empire, TurnStep::Produced, TurnStep::BillPaid);
    expenses::pay(empire, galaxy, bill, paid, rng);
}

/// Step 12, after the food market: feeds the people, then the army.
pub fn feed(empire: &mut Empire, to_people: i32, to_army: i32) -> Feeding {
    advance(empire, TurnStep::BillPaid, TurnStep::Fed);
    food::feed(empire, to_people, to_army)
}

/// Step 16: Government Spending is over.
pub fn finish_spending(empire: &mut Empire) {
    advance(empire, TurnStep::Fed, TurnStep::Spent);
}

/// What the end of the turn reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnEnd {
    pub population: PopulationReport,
    pub civil_war: Option<CivilWarReport>,
    /// Desertions from an unpaid military.
    pub deserted: Military,
}

/// Steps 22..27: population, score, the Coordinator's favor, civil war,
/// the army and the production drift; then the turn is counted.
pub fn finish(empire: &mut Empire, galaxy: &mut Galaxy, rng: &mut Rng) -> TurnEnd {
    advance(empire, TurnStep::Spent, TurnStep::None);
    let population = population::grow(empire, rng);
    empire.update_score();
    coordinator::update_favor(empire);
    let civil_war = civil_war::run(empire, galaxy);
    let deserted = expenses::army_consequences(empire);
    production::drift(empire);
    // RE-CHECK(flow): where the original counts the turn (48cb:2454 adjusts
    // +0x194 and +0x196 after most steps) [orig 48cb:2454]
    empire.turn += 1;
    empire.turns_used += 1;
    TurnEnd {
        population,
        civil_war,
        deserted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::planets::PlanetType;
    use crate::samples;

    fn start_and_produce(
        empire: &mut Empire,
        galaxy: &Galaxy,
        others: &[&Empire],
        rng: &mut Rng,
    ) -> ProductionReport {
        start(empire, galaxy);
        produce(empire, others, rng)
    }

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    fn play_turn(empire: &mut Empire, galaxy: &mut Galaxy, rng: &mut Rng) -> TurnEnd {
        start_and_produce(empire, galaxy, &[], rng);
        let bill = expenses::bill(empire, galaxy);
        let paid = expenses::automatic_payment(&bill, empire.money);
        pay_bill(empire, galaxy, &bill, &paid, rng);
        let need = food::needs(empire);
        feed(empire, need.people, need.army);
        finish_spending(empire);
        finish(empire, galaxy, rng)
    }

    #[test]
    fn a_whole_turn_of_the_turn5_sample() {
        let mut empire = samples::turn5();
        let mut g = galaxy();
        let mut rng = Rng::new(2026, 10);
        let end = play_turn(&mut empire, &mut g, &mut rng);

        assert_eq!(empire.turn_step, TurnStep::None);
        assert_eq!((empire.turn, empire.turns_used), (-14, 1));
        // Exactly as in the turn6 sample: 2427 grown, 387 eaten by the
        // people and 162 × 3 / 100 = 4 by the army (soldiers after
        // production).
        assert_eq!(empire.food, 2036);
        assert!(end.civil_war.is_none());
        assert_eq!(end.deserted, Military::default());
        assert_eq!(empire.army_effectiveness, 100);
        assert_eq!(
            empire.planets[PlanetType::Ore].current_production,
            2447,
            "drift"
        );
        assert!(end.population.net_change > 0);
        assert_eq!(turns_left(&empire), 4);
    }

    #[test]
    fn the_same_seed_replays_the_same_turn() {
        let run = || {
            let mut empire = samples::turn5();
            let mut g = galaxy();
            let mut rng = Rng::new(7, 7);
            let end = play_turn(&mut empire, &mut g, &mut rng);
            (empire, g, end, rng.state())
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn hunger_and_unpaid_bills_carry_into_the_end_of_the_turn() {
        let mut empire = samples::turn5();
        empire.army_effectiveness = 50;
        let mut g = galaxy();
        let mut rng = Rng::new(1, 2);
        start_and_produce(&mut empire, &g, &[], &mut rng);
        let bill = expenses::bill(&empire, &g);
        pay_bill(&mut empire, &mut g, &bill, &Bill::default(), &mut rng);
        // Nothing paid: about -95 %, so 50 % effectiveness goes below 0.
        assert!(empire.turn_state.effectiveness_after_pay < 0);
        feed(&mut empire, 0, 0);
        finish_spending(&mut empire);
        let end = finish(&mut empire, &mut g, &mut rng);
        let war = end.civil_war.unwrap();
        assert!(matches!(war.uprising, civil_war::Uprising::CivilWar(_)));
        assert_eq!(empire.army_effectiveness, 0);
        assert!(end.deserted.soldiers > 0);
    }

    #[test]
    fn the_previous_turns_shortfall_is_cleared() {
        let mut empire = samples::turn5();
        empire.turn_state.army_shortfall = true;
        empire.turn_state.effectiveness_change = -21;
        start_and_produce(&mut empire, &galaxy(), &[], &mut Rng::new(0, 0));
        assert_eq!(empire.turn_state, TurnState::default());
    }

    #[test]
    fn free_trade_partners_pay_trade_taxes() {
        let mut partner = samples::turn5();
        partner.number = 4;
        partner.name = "Partner".into();
        partner.population = 1000;
        let mut stranger = partner.clone();
        stranger.number = 5;
        let others = [&partner, &stranger];

        let mut alone = samples::turn5();
        let base = start_and_produce(&mut alone, &galaxy(), &others, &mut Rng::new(4, 4))
            .taxes
            .unwrap();

        let mut trader = samples::turn5();
        trader.treaties[4].kind = TreatyKind::FreeTrade;
        let taxes = start_and_produce(&mut trader, &galaxy(), &others, &mut Rng::new(4, 4))
            .taxes
            .unwrap();
        // The same draws, plus rnd(16) × 1000 for the one partner.
        assert_eq!((taxes - base) % 1000, 0);
        assert!((base..=base + 15_000).contains(&taxes));
    }

    #[test]
    #[should_panic(expected = "needs Produced first")]
    fn steps_run_in_order() {
        let mut empire = samples::turn5();
        pay_bill(
            &mut empire,
            &mut galaxy(),
            &Bill::default(),
            &Bill::default(),
            &mut Rng::new(0, 0),
        );
    }
}
