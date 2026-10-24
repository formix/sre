//! Covert operations, turn step 14 (`docs/game/attacks.md`, "Covert
//! operations"; segment `409b`, delayed effects in `4c47`).
//!
//! Not yet: "Bribe spy" (it needs the double agents of turn step 17).

use crate::empire::Empire;
use crate::money;
use crate::pair_mut;
use crate::rng::Rng;
use crate::treaty::Treaty;

/// The operations, in the menu's order (`409b:0a6d`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Spy,
    InsurgentAid,
    SetUp,
    Dissension,
    Demoralize,
    Bombing,
    Infiltration,
    Hostages,
    Bribe,
}

impl Operation {
    pub const ALL: [Operation; 9] = [
        Operation::Spy,
        Operation::InsurgentAid,
        Operation::SetUp,
        Operation::Dissension,
        Operation::Demoralize,
        Operation::Bombing,
        Operation::Infiltration,
        Operation::Hostages,
        Operation::Bribe,
    ];

    /// The cost (`409b:0a87`): a spy costs 880 under protection.
    pub fn cost(self, me: &Empire) -> i32 {
        match self {
            Operation::Spy if me.turn < 0 => 880,
            Operation::Spy => 3_100,
            Operation::InsurgentAid => 10_000,
            Operation::SetUp => 20_000,
            Operation::Dissension => 25_000,
            Operation::Demoralize | Operation::Bombing | Operation::Infiltration => 30_000,
            Operation::Hostages | Operation::Bribe => 50_000,
        }
    }

    /// The operations that end the treaty with the target once paid
    /// (`409b:0508`); spying, infiltration and bribing leave it alone.
    pub fn ends_treaty(self) -> bool {
        !matches!(
            self,
            Operation::Spy | Operation::Infiltration | Operation::Bribe
        )
    }

    /// A stable number for storage and the per-turn record.
    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<Operation> {
        Operation::ALL.get(usize::from(code)).copied()
    }
}

/// The two strengths of the success test (`409b:0197`): each side's agents
/// against the other's size, a fifth of each added to the other, halved
/// together until both fit in 32000.
fn strengths(me: &Empire, target: &Empire) -> (i64, i64) {
    let a = i64::from(me.agents) * (i64::from(target.planets.total()) + 300);
    let d = i64::from(target.agents) * (i64::from(me.planets.total()) + 300);
    let (mut a, mut d) = (a + d / 5, d + a / 5);
    while a > 32_000 || d > 32_000 {
        a /= 2;
        d /= 2;
    }
    (a, d)
}

/// The success test (`409b:0197`). `rnd(d)` is drawn before `rnd(a)`.
// RE-CHECK(formula): read from the disassembly, not tested [orig 409b:0197]
pub fn succeeds(me: &Empire, target: &Empire, rng: &mut Rng) -> bool {
    if me.number == target.number {
        return true;
    }
    let (a, d) = strengths(me, target);
    if a == 0 {
        return false;
    }
    if d == 0 {
        return true;
    }
    let rd = i64::from(rng.rnd(d as i32));
    let ra = i64::from(rng.rnd(a as i32));
    a + rd > d + ra
}

/// "Chance of success:" (`409b:0000`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chance {
    Nonexistent,
    VerySlim,
    Slim,
    Unfavorable,
    Fair,
    Favorable,
    Good,
    FairlyGood,
    AlmostCertain,
}

/// The two strengths halved together until one falls below 2, then the
/// other one's size picks the word.
// RE-CHECK(formula): the strengths are taken as those of the success test
// [orig 409b:0000]
pub fn chance(me: &Empire, target: &Empire) -> Chance {
    let (mut a, mut d) = strengths(me, target);
    while a >= 2 && d >= 2 {
        a /= 2;
        d /= 2;
    }
    if a == d {
        Chance::Fair
    } else if a < 2 {
        match d {
            ..4 => Chance::Unfavorable,
            4..8 => Chance::Slim,
            8..16 => Chance::VerySlim,
            _ => Chance::Nonexistent,
        }
    } else {
        match a {
            ..4 => Chance::Favorable,
            4..8 => Chance::Good,
            8..16 => Chance::FairlyGood,
            _ => Chance::AlmostCertain,
        }
    }
}

/// Why an operation cannot start (`409b:084d`, `409b:033d`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// "You cannot afford that."
    CannotAfford,
    /// No covert agent to send.
    NoAgents,
    /// "But you have already performed covert ops with that empire!  Limit
    /// one empire per turn."
    AlreadyThisTurn,
}

pub fn check(me: &Empire, target: usize, op: Operation) -> Result<(), Refusal> {
    if me.turn_state.covert_targets & (1 << target) != 0 {
        return Err(Refusal::AlreadyThisTurn);
    }
    if me.money < op.cost(me) {
        return Err(Refusal::CannotAfford);
    }
    if me.agents < 1 {
        return Err(Refusal::NoAgents);
    }
    Ok(())
}

/// Pays the operation, marks the target for this turn and, for most
/// operations, ends the treaty between the two empires (`409b:0508`).
pub fn pay(me: &mut Empire, target: &mut Empire, op: Operation) {
    me.money = money::debit(me.money, op.cost(me));
    me.turn_state.covert_targets |= 1 << target.number;
    if op.ends_treaty() {
        end_treaty(me, target);
    }
}

/// The treaty reset of the attacks (`3b7a:0884`), on both sides.
pub fn end_treaty(a: &mut Empire, b: &mut Empire) {
    let pending = b.treaties[a.number].pending;
    b.treaties[a.number] = Treaty {
        pending,
        ..Treaty::default()
    };
    a.treaties[b.number] = Treaty::default();
}

/// A failed operation costs the agent.
fn lose_agent(me: &mut Empire) {
    me.agents = (me.agents - 1).max(0);
}

/// "Send spy": `true` when the spy reports (the target's status screen).
pub fn spy(me: &mut Empire, target: &Empire, rng: &mut Rng) -> bool {
    let ok = succeeds(me, target, rng);
    if !ok {
        lose_agent(me);
    }
    ok
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsurgentAid {
    /// "That empire already is UNDER COUP."
    AlreadyTop,
    /// "Your spy was successful in raising X's insurgency to <state>."
    Raised(i16),
    /// "... was caught trying to aid insurgents and was executed!"
    Caught,
}

/// Insurgent aid: the success test once per level the target's insurgency
/// already has, then one level more (`409b:0f87..12d2`).
// RE-CHECK(flow): the repeated test is read from the loop at 409b:1061
// [orig 409b:1061]
pub fn insurgent_aid(me: &mut Empire, target: &mut Empire, rng: &mut Rng) -> InsurgentAid {
    if target.violence >= 7 {
        return InsurgentAid::AlreadyTop;
    }
    for _ in 0..target.violence.max(1) {
        if !succeeds(me, target, rng) {
            lose_agent(me);
            return InsurgentAid::Caught;
        }
    }
    target.violence_up();
    InsurgentAid::Raised(target.violence)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bombing {
    /// "You successfully destroyed all (the food)."
    AllFood(i32),
    /// "You destroyed some (food)."
    HalfFood(i32),
    /// Caught; `blew_up` picks the agent's end ("accidentally blew himself
    /// up" or "was electrocuted").
    Caught { blew_up: bool },
}

/// Bombing operations (`409b:1a44..1dc0`): 2 times in 3 all the target's
/// food, otherwise half.
// RE-CHECK(formula): read from the messages and the draws [orig 409b:1ceb]
pub fn bombing(me: &mut Empire, target: &mut Empire, rng: &mut Rng) -> Bombing {
    if !succeeds(me, target, rng) {
        lose_agent(me);
        return Bombing::Caught {
            blew_up: rng.rnd(2) == 0,
        };
    }
    if rng.rnd(3) < 2 {
        let food = target.food.max(0);
        target.food -= food;
        Bombing::AllFood(food)
    } else {
        let food = target.food.max(0) / 2;
        target.food -= food;
        Bombing::HalfFood(food)
    }
}

/// Infiltration, "Diplomatic Status": `true` when the target's relations
/// are shown.
pub fn diplomatic_status(me: &mut Empire, target: &Empire, rng: &mut Rng) -> bool {
    spy(me, target, rng)
}

/// Infiltration, "Intercept Messages" (`409b:1ed6..208d`): the agent is
/// planted, so it is spent whatever happens, before the success test. On
/// success it reports the target's next message ([`crate::message::send`]).
pub fn intercept(me: &mut Empire, target: &mut Empire, rng: &mut Rng) -> bool {
    lose_agent(me);
    // At 255 interceptions waiting, the original fails the operation.
    if target.intercepts[me.number] == u8::MAX || !succeeds(me, target, rng) {
        return false;
    }
    target.intercepts[me.number] += 1;
    true
}

/// An operation that acts later (`CovertOp.II`): resolved at the target's
/// next turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mission {
    pub operation: Operation,
    pub sender: usize,
    pub target: usize,
    /// Set-up: the empire framed as the attacker.
    pub framed: Option<usize>,
    /// Decided when sent (`+0x12`).
    pub success: bool,
}

/// Sends an agent on a delayed operation: it leaves at once.
pub fn send(
    empires: &mut [Empire],
    me: usize,
    target: usize,
    operation: Operation,
    framed: Option<usize>,
    rng: &mut Rng,
) -> Mission {
    let mut success = succeeds(&empires[me], &empires[target], rng);
    if let Some(f) = framed.and_then(|slot| empires.iter().position(|e| e.number == slot)) {
        // A set-up involves both empires (two tests).
        success &= succeeds(&empires[me], &empires[f], rng);
    }
    lose_agent(&mut empires[me]);
    Mission {
        operation,
        sender: empires[me].number,
        target: empires[target].number,
        framed,
        success,
    }
}

/// What a mission did, for the reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// "N soldiers dissented from your army due to propaganda."
    Dissension(i32),
    /// "Mysterious shipments of alcohol demoralized your troops."
    Demoralized(i8),
    /// "Terrorists took hostages and you had to pay N credits as ransom."
    Ransom(i32),
    /// The framed empire seems to have attacked: their treaty is over.
    SetUp,
    /// The agent was caught and executed.
    Failed,
}

/// Resolves a mission at the target's turn (`4c47:052e` dissension,
/// `0bf3` demoralize, `1292` hostages, `1bc9` set-up). On success the
/// sender's agent comes back.
// RE-CHECK(formula): read from the disassembly, not tested; the agent is
// assumed back after hostages too [orig 4c47:1292]
pub fn resolve(empires: &mut [Empire], mission: &Mission, rng: &mut Rng) -> Outcome {
    let find = |empires: &[Empire], slot: usize| empires.iter().position(|e| e.number == slot);
    let (Some(target), Some(sender)) =
        (find(empires, mission.target), find(empires, mission.sender))
    else {
        return Outcome::Failed;
    };
    if !mission.success || target == sender {
        return Outcome::Failed;
    }
    let outcome = match mission.operation {
        Operation::Dissension => {
            let t = &mut empires[target];
            let lost = t.soldiers / (rng.rnd(7) + 9);
            t.soldiers -= lost;
            Outcome::Dissension(lost)
        }
        Operation::Demoralize => {
            let t = &mut empires[target];
            let eff = i32::from(t.army_effectiveness);
            let lost = eff / (rng.rnd(7) + 7);
            t.army_effectiveness = (eff - lost).clamp(0, 100) as i8;
            Outcome::Demoralized(lost as i8)
        }
        Operation::Hostages => {
            let (s, t) = pair_mut(empires, sender, target);
            let from_money = t.money.max(0) / (rng.rnd(3) + 5);
            let from_bank = t.bank.max(0) / (rng.rnd(5) + 7);
            t.money -= from_money;
            t.bank -= from_bank;
            let ransom = from_money + from_bank;
            s.money = money::credit(s.money, ransom);
            Outcome::Ransom(ransom)
        }
        Operation::SetUp => {
            if let Some(f) = mission.framed.and_then(|slot| find(empires, slot))
                && f != target
            {
                let (a, b) = pair_mut(empires, f, target);
                end_treaty(a, b);
            }
            Outcome::SetUp
        }
        _ => return Outcome::Failed,
    };
    empires[sender].agents += 1;
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;
    use crate::treaty::TreatyKind;

    fn two() -> Vec<Empire> {
        let mut a = samples::turn5();
        a.money = 1_000_000;
        a.agents = 100;
        a.turn = 3;
        let mut b = samples::turn5();
        b.number = 1;
        b.turn = 3;
        b.food = 5_000;
        b.soldiers = 1_000;
        vec![a, b]
    }

    #[test]
    fn a_planted_spy_costs_its_agent_and_waits_for_a_message() {
        let (mut me, mut target) = (samples::turn5(), samples::turn5());
        me.agents = 1_000;
        target.number = 1;
        target.agents = 0;
        let mut planted = 0;
        for seed in 0..20 {
            let before = target.intercepts[me.number];
            if intercept(&mut me, &mut target, &mut Rng::new(seed, 1)) {
                assert_eq!(target.intercepts[me.number], before + 1);
                planted += 1;
            }
        }
        assert_eq!(me.agents, 980, "every agent stays planted");
        assert!(planted > 0);
        target.intercepts[me.number] = u8::MAX;
        assert!(!intercept(&mut me, &mut target, &mut Rng::new(1, 1)));
    }

    #[test]
    fn costs_and_checks() {
        let mut e = two();
        assert_eq!(Operation::Spy.cost(&e[0]), 3_100);
        e[0].turn = -2;
        assert_eq!(Operation::Spy.cost(&e[0]), 880);
        assert_eq!(check(&e[0], 1, Operation::Bribe), Ok(()));
        e[0].money = 49_999;
        assert_eq!(
            check(&e[0], 1, Operation::Bribe),
            Err(Refusal::CannotAfford)
        );
        e[0].money = 100_000;
        let (a, b) = pair_mut(&mut e, 0, 1);
        pay(a, b, Operation::Bombing);
        assert_eq!(a.money, 70_000);
        assert_eq!(check(a, 1, Operation::Spy), Err(Refusal::AlreadyThisTurn));
        a.turn_state.covert_targets = 0;
        a.agents = 0;
        assert_eq!(check(a, 1, Operation::Spy), Err(Refusal::NoAgents));
    }

    #[test]
    fn the_success_test() {
        let mut e = two();
        // A target without agents still resists with a fifth of the
        // attacker's strength: 5 to 1.
        assert_eq!(chance(&e[0], &e[1]), Chance::FairlyGood);
        let wins = (0..200)
            .filter(|&s| succeeds(&e[0], &e[1], &mut Rng::new(s, 0)))
            .count();
        // a + rnd(d) > d + rnd(a) fails when rnd(a) - rnd(d) reaches a - d:
        // about 12 % of the time here.
        assert!((150..195).contains(&wins), "{wins}");
        // The other way round: 1 to 5.
        e[0].agents = 0;
        e[1].agents = 100;
        assert_eq!(chance(&e[0], &e[1]), Chance::VerySlim);
        e[0].agents = 100;
        assert_eq!(chance(&e[0], &e[1]), Chance::Fair);
        let wins = (0..400)
            .filter(|&s| succeeds(&e[0], &e[1], &mut Rng::new(s, 0)))
            .count();
        assert!((100..300).contains(&wins), "{wins}");
    }

    #[test]
    fn insurgents_need_one_success_per_level() {
        let mut e = two();
        let (a, b) = pair_mut(&mut e, 0, 1);
        assert_eq!(
            insurgent_aid(a, b, &mut Rng::new(0, 0)),
            InsurgentAid::Raised(1)
        );
        b.violence = 7;
        assert_eq!(
            insurgent_aid(a, b, &mut Rng::new(0, 0)),
            InsurgentAid::AlreadyTop
        );
        b.violence = 3;
        b.agents = 100_000;
        a.agents = 1;
        assert_eq!(
            insurgent_aid(a, b, &mut Rng::new(0, 0)),
            InsurgentAid::Caught
        );
        assert_eq!(a.agents, 0);
    }

    #[test]
    fn bombs_take_all_or_half_the_food() {
        let mut seen = (false, false);
        for seed in 0..40 {
            let mut e = two();
            let (a, b) = pair_mut(&mut e, 0, 1);
            match bombing(a, b, &mut Rng::new(seed, 0)) {
                Bombing::AllFood(n) => {
                    assert_eq!((n, b.food), (5_000, 0));
                    seen.0 = true;
                }
                Bombing::HalfFood(n) => {
                    assert_eq!((n, b.food), (2_500, 2_500));
                    seen.1 = true;
                }
                Bombing::Caught { .. } => assert_eq!(a.agents, 99),
            }
        }
        assert_eq!(seen, (true, true));
    }

    #[test]
    fn missions_act_at_the_targets_turn() {
        let mut e = two();
        e[1].money = 600_000;
        e[1].bank = 700_000;
        let mission = Mission {
            success: true,
            ..send(&mut e, 0, 1, Operation::Hostages, None, &mut Rng::new(1, 1))
        };
        assert_eq!(e[0].agents, 99);
        let money = e[0].money;
        let Outcome::Ransom(ransom) = resolve(&mut e, &mission, &mut Rng::new(2, 2)) else {
            panic!("no ransom");
        };
        assert!(ransom >= 600_000 / 7 + 700_000 / 11);
        assert_eq!(e[0].money, money + ransom);
        assert_eq!(e[0].agents, 100);

        let mission = Mission {
            success: true,
            ..send(
                &mut e,
                0,
                1,
                Operation::Dissension,
                None,
                &mut Rng::new(1, 1),
            )
        };
        let Outcome::Dissension(lost) = resolve(&mut e, &mission, &mut Rng::new(3, 3)) else {
            panic!("no dissension");
        };
        assert!((1_000 / 15..=1_000 / 9).contains(&lost));
        assert_eq!(e[1].soldiers, 1_000 - lost);

        let failed = Mission {
            success: false,
            ..mission
        };
        assert_eq!(
            resolve(&mut e, &failed, &mut Rng::new(0, 0)),
            Outcome::Failed
        );
    }

    #[test]
    fn a_set_up_ends_the_framed_empires_treaty() {
        let mut e = two();
        let mut c = samples::turn5();
        c.number = 2;
        e.push(c);
        let pact = Treaty {
            days_left: 9,
            kind: TreatyKind::TotalDefense,
            ..Treaty::default()
        };
        e[1].treaties[2] = pact;
        e[2].treaties[1] = pact;
        let mission = (0..)
            .map(|seed| {
                let mut trial = e.clone();
                send(
                    &mut trial,
                    0,
                    1,
                    Operation::SetUp,
                    Some(2),
                    &mut Rng::new(seed, 5),
                )
            })
            .find(|m| m.success)
            .unwrap();
        assert_eq!(
            resolve(&mut e, &mission, &mut Rng::new(0, 0)),
            Outcome::SetUp
        );
        assert_eq!(e[1].treaties[2], Treaty::default());
        assert_eq!(e[2].treaties[1], Treaty::default());
    }
}
