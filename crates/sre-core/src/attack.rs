//! Attacks between empires, turn step 20 (`docs/game/attacks.md`): the
//! permission check, the conventional invasion, the guerilla ambush and
//! the nuclear, chemical and psionic attacks.
//!
//! Not yet: the pirate raid and the spy on pirates (they come with the
//! pirates), and the covert operations (turn step 14).

use crate::empire::{Empire, weapon};
use crate::galaxy::Galaxy;
use crate::pair_mut;
use crate::planets::PlanetType;
use crate::rng::Rng;
use crate::treaty::{Treaty, TreatyKind};

/// Why an attack is refused (`5c5b:0000`, `508f:0000`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// "You can not attack X because that empire is under protection!"
    Protected,
    /// "Your Neutrality Treaty prevents you from attacking."
    Neutrality,
    /// "You cannot attack your allies unless you first break the treaty
    /// from the Diplomacy Menu."
    Allied,
    /// "That empire has collapsed!"
    Collapsed,
    /// Under protection, to give it up: "You do not have enough defense /
    /// soldiers to be out of protection yet.", "Your empire is too small
    /// to be out of protection yet."
    NeedDefense,
    NeedSoldiers,
    TooSmall,
}

/// What the attacker is told before going on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permission {
    /// "You have a <treaty> with X": the treaty in the target's entry.
    pub treaty: Option<Treaty>,
    /// A treaty that ran out: "Do you wish to continue".
    pub ask_continue: bool,
    /// The attacker is under protection and would give it up: "Are you
    /// sure you would like to void your protection by attacking".
    pub void_protection: bool,
}

/// Units a protected empire needs to give up its protection.
const PROTECTION_MINIMUM: i32 = 200;

/// The checks before any attack (`5c5b:0000`, then `508f:0000`).
// RE-CHECK(flow): the order of the checks is read from the code, not
// tested beyond the treaty rules of issue #6 [orig 5c5b:0000]
pub fn may_attack(attacker: &Empire, target: &Empire) -> Result<Permission, Refusal> {
    if target.turn < 0 {
        return Err(Refusal::Protected);
    }
    let treaty = target.treaties[attacker.number];
    if treaty.kind == TreatyKind::NeutralityPeace {
        return Err(Refusal::Neutrality);
    }
    if treaty.days_left > 0 && treaty.kind != TreatyKind::NoRelations {
        return Err(Refusal::Allied);
    }
    if target.planets.total() == 0 || target.population == 0 {
        return Err(Refusal::Collapsed);
    }
    let void_protection = attacker.turn < 0;
    if void_protection {
        if attacker.defense_stations < PROTECTION_MINIMUM {
            return Err(Refusal::NeedDefense);
        }
        if attacker.soldiers < PROTECTION_MINIMUM {
            return Err(Refusal::NeedSoldiers);
        }
        if attacker.planets.total() < PROTECTION_MINIMUM {
            return Err(Refusal::TooSmall);
        }
    }
    let has_treaty = treaty.kind != TreatyKind::NoRelations;
    Ok(Permission {
        treaty: has_treaty.then_some(treaty),
        // Observed (issue #6): with No Relations nothing is asked.
        ask_continue: has_treaty,
        void_protection,
    })
}

/// The attack goes ahead: protection given up if needed (`508f:00d4`), and
/// the treaty between the two empires reset on both sides (`5c5b:02d1`),
/// so a treaty never survives an attack.
pub fn begin(attacker: &mut Empire, target: &mut Empire) {
    if attacker.turn < 0 {
        attacker.turn = 0;
        // The original subtracts the new turn (0) from the score: a no-op,
        // kept [orig 508f:00e1].
    }
    let pending = target.treaties[attacker.number].pending;
    target.treaties[attacker.number] = Treaty {
        pending,
        ..Treaty::default()
    };
    attacker.treaties[target.number] = Treaty::default();
}

/// Forces sent into an invasion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Forces {
    pub soldiers: i32,
    pub fighters: i32,
    pub heavy_cruisers: i32,
    pub light_cruisers: i32,
}

/// The most the attacker can send (`3b7a:051c..0700`): 50 soldiers per
/// general, 100 fighters per carrier (100,000 with a mothership); every
/// cruiser. `short` when generals or carriers are missing for the rest
/// ("You do not have enough generals and carriers to lead all your forces
/// into battle.").
///
/// Remake difference (`docs/original-bugs.md`): the original writes
/// `carriers * 100 + mothership ? 100000 : 0`, which C reads as
/// `(carriers * 100 + mothership) ? 100000 : 0`: one carrier lets 100,000
/// fighters fly. The remake uses the rule meant.
pub fn max_forces(attacker: &Empire) -> (Forces, bool, bool) {
    let mothership = if attacker.weapons & weapon::MOTHERSHIP != 0 {
        100_000
    } else {
        0
    };
    let soldier_room = attacker.generals.saturating_mul(50);
    let fighter_room = attacker
        .carriers
        .saturating_mul(100)
        .saturating_add(mothership);
    (
        Forces {
            soldiers: attacker.soldiers.min(soldier_room),
            fighters: attacker.fighters.min(fighter_room),
            heavy_cruisers: attacker.heavy_cruisers,
            light_cruisers: attacker.light_cruisers,
        },
        attacker.soldiers > soldier_room,
        attacker.fighters > fighter_room,
    )
}

/// The help of one ally (`3b7a:0bc4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllyHelp {
    pub ally: usize,
    pub soldiers: i32,
    pub heavy_cruisers: i32,
    /// Lost in the battle (charged in proportion).
    pub soldiers_lost: i32,
    pub heavy_cruisers_lost: i32,
}

/// What an invasion did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invasion {
    /// The battle's score; > 0 = the attacker won.
    pub score: i32,
    /// "N soldiers are drafted."; the defender lost a tenth of it in
    /// millions of people.
    pub drafted: i32,
    pub allies: Vec<AllyHelp>,
    /// Planets captured, by type.
    pub planets: [i32; PlanetType::COUNT],
    pub credits: i32,
    /// The attacker's losses (a third of the battle's).
    pub attacker_lost: Forces,
    pub generals_lost: i32,
    pub carriers_lost: i32,
    /// The defender's own losses: soldiers, defense stations (in
    /// `fighters`), heavy and light cruisers.
    pub defender_lost: Forces,
    /// The defender has no planets left ("is completely destroyed!!!").
    pub wiped_out: bool,
}

impl Invasion {
    pub fn planets_taken(&self) -> i32 {
        self.planets.iter().sum()
    }

    pub fn won(&self) -> bool {
        self.score > 0
    }
}

/// `muldiv` (`3b7a:00a9`): `a * b / c` without overflow.
fn muldiv(a: i32, b: i32, c: i32) -> i32 {
    if c == 0 {
        return 0;
    }
    (i64::from(a) * i64::from(b) / i64::from(c)) as i32
}

fn clamp_percent(value: i32) -> i8 {
    value.clamp(0, 100) as i8
}

/// Pools: 0 soldiers, 1 fighters (defense stations for the defender),
/// 2 heavy cruisers, 3 light cruisers.
type Pools = [i32; 4];

/// Removes `chunk` from the first pool of `order` that is not empty
/// (`3b7a:0035`).
fn lose(pools: &mut Pools, chunks: &Pools, order: [usize; 4]) {
    if let Some(&i) = order.iter().find(|&&i| pools[i] > 0) {
        pools[i] = (pools[i] - chunks[i]).max(0);
    }
}

/// The conventional invasion (`3b7a:0325`). `attacker` and `defender` are
/// indexes in `empires`, which holds every empire (the allies too). The
/// attack must have been allowed and begun ([`may_attack`], [`begin`]).
// RE-CHECK(formula): read from the disassembly; the allies' help and the
// loss sharing are verified (issue #8), the battle and the outcome are not
// [orig 3b7a:0325]
pub fn invade(
    empires: &mut [Empire],
    attacker: usize,
    defender: usize,
    sent: Forces,
    rng: &mut Rng,
) -> Invasion {
    let defender_slot = empires[defender].number;
    // The defender drafts soldiers; a tenth of them, in millions of people,
    // is lost.
    let drafted = {
        let d = &mut empires[defender];
        let drafted = d.population / 100 * i32::from(d.draft_rate);
        d.population = (d.population - drafted / 10).max(0);
        drafted
    };
    // The allies whose own entry for the defender has nothing pending send
    // their share (verified, issue #8: the division comes first).
    let mut allies = Vec::new();
    for (i, e) in empires.iter().enumerate() {
        if i == attacker || i == defender {
            continue;
        }
        let t = e.treaties[defender_slot];
        if t.pending != crate::treaty::PendingAction::None {
            continue;
        }
        let soldiers = e.soldiers / 100 * i32::from(t.soldiers_percent);
        let heavy_cruisers = e.heavy_cruisers / 100 * i32::from(t.cruisers_percent);
        if soldiers > 0 || heavy_cruisers > 0 {
            allies.push((i, soldiers, heavy_cruisers));
        }
    }
    let ally_soldiers: i32 = allies.iter().map(|a| a.1).sum();
    let ally_cruisers: i32 = allies.iter().map(|a| a.2).sum();

    let (att, def) = (&empires[attacker], &empires[defender]);
    let att_start: Pools = [
        sent.soldiers,
        sent.fighters,
        sent.heavy_cruisers,
        sent.light_cruisers,
    ];
    let def_start: Pools = [
        def.soldiers + drafted + ally_soldiers,
        def.defense_stations,
        def.heavy_cruisers + ally_cruisers,
        def.light_cruisers,
    ];
    let chunks: Pools = std::array::from_fn(|i| (att_start[i] + def_start[i]) / 50 + 1);
    let (att_eff, def_eff) = (
        i32::from(att.army_effectiveness),
        i32::from(def.army_effectiveness),
    );
    let (att_ship, def_ship) = (i32::from(att.command_ship), i32::from(def.command_ship));

    let (mut a, mut d) = (att_start, def_start);
    let (init_a, init_d): (i32, i32) = (a.iter().sum(), d.iter().sum());
    let mut round = 0;
    loop {
        // Eight duels, each one draw.
        if round >= 3 && rng.rnd(200) < def_eff + 90 {
            lose(&mut a, &chunks, [0, 2, 1, 3]);
        }
        if round >= 3 && rng.rnd(200) < att_eff + 90 {
            lose(&mut d, &chunks, [0, 2, 1, 3]);
        }
        if round >= 2 && rng.rnd(200) < 100 {
            lose(&mut a, &chunks, [1, 0, 2, 3]);
        }
        if round >= 2 && rng.rnd(200) < 100 {
            lose(&mut d, &chunks, [1, 0, 2, 3]);
        }
        // RE-CHECK(bug): the original passes the defender's light cruisers
        // in this list (3b7a:1289); the remake takes the attacker's own
        // [orig 3b7a:1289]
        if round >= 5 && rng.rnd(200) < def_ship / 2 + 50 {
            lose(&mut a, &chunks, [2, 3, 1, 0]);
        }
        if round >= 5 && rng.rnd(200) < att_ship / 2 + 50 {
            lose(&mut d, &chunks, [2, 3, 1, 0]);
        }
        if rng.rnd(200) < 100 {
            lose(&mut a, &chunks, [3, 2, 1, 0]);
        }
        if rng.rnd(200) < 100 {
            lose(&mut d, &chunks, [3, 2, 1, 0]);
        }
        round += 1;
        if round > 77
            || a.iter().sum::<i32>() <= init_a / 10
            || d.iter().sum::<i32>() <= init_d / 10
        {
            break;
        }
    }

    let mut score = 0;
    for i in 0..4 {
        let (x, y) = (a[i], d[i]);
        score += i32::from(x > 0) + i32::from(x > 2 * y) - i32::from(y > 0) - i32::from(y > 2 * x);
    }

    let mut report = Invasion {
        score,
        drafted,
        allies: Vec::new(),
        planets: [0; PlanetType::COUNT],
        credits: 0,
        attacker_lost: Forces::default(),
        generals_lost: 0,
        carriers_lost: 0,
        defender_lost: Forces::default(),
        wiped_out: false,
    };

    {
        let (att, def) = pair_mut(empires, attacker, defender);
        if score > 0 {
            let mut gain = score * 2;
            if att.net_worth() > def.net_worth() && att.planets.total() > def.planets.total() {
                gain = gain / 3 + 1;
            }
            report.score = gain;
            let divisor = (20 / gain + 1).max(3);
            let mut take = [0; PlanetType::COUNT];
            for (i, t) in PlanetType::ALL.into_iter().enumerate() {
                let count = def.planets.count(t);
                let mut n = count / divisor;
                if n == 0 && count > 0 {
                    n = 1;
                }
                if n == 1 && count > 1 {
                    n = 2;
                }
                take[i] = n.min(count);
            }
            let wanted = def.planets.total() / divisor;
            while take.iter().sum::<i32>() < wanted {
                let i = rng.rnd(PlanetType::COUNT as i32) as usize;
                if def.planets.count(PlanetType::ALL[i]) > take[i] {
                    take[i] += 1;
                }
            }
            let credits = def.money / divisor;

            att.army_effectiveness = clamp_percent(i32::from(att.army_effectiveness) - 13);
            att.command_ship = clamp_percent(i32::from(att.command_ship) - 7);
            def.army_effectiveness = clamp_percent(i32::from(def.army_effectiveness) - 3);
            def.command_ship = clamp_percent(i32::from(def.command_ship) - (rng.rnd(5) + 2));
            for (i, t) in PlanetType::ALL.into_iter().enumerate() {
                def.planets[t].count -= take[i];
                att.planets[t].count += take[i];
            }
            def.money -= credits;
            att.money = crate::money::credit(att.money, credits);
            let taken: i32 = take.iter().sum();
            att.score += muldiv(def.score, gain, 10) + taken * 17;
            def.score = (def.score - muldiv(def.score, gain, 20) - taken * 7).max(0);
            if def.planets.total() == 0 {
                att.score += def.score;
                def.score = 0;
                report.wiped_out = true;
            }
            report.planets = take;
            report.credits = credits;
        } else {
            att.command_ship =
                clamp_percent(i32::from(att.command_ship) - (rng.rnd(7) + rng.rnd(3) + 3));
            att.army_effectiveness = clamp_percent(i32::from(att.army_effectiveness) + score);
            def.command_ship = clamp_percent(i32::from(def.command_ship) - 5);
            def.army_effectiveness = clamp_percent(i32::from(def.army_effectiveness) - 4);
            att.score = (att.score - (rng.rnd(100) + 110)).max(0);
        }

        // Real losses are a third of the battle's (3b7a:1f7a).
        let lost: Pools = std::array::from_fn(|i| (att_start[i] - a[i]) / 3);
        att.soldiers -= lost[0];
        att.fighters -= lost[1];
        att.heavy_cruisers -= lost[2];
        att.light_cruisers -= lost[3];
        report.attacker_lost = Forces {
            soldiers: lost[0],
            fighters: lost[1],
            heavy_cruisers: lost[2],
            light_cruisers: lost[3],
        };
        report.generals_lost = ((lost[0] + 50) / 200).min(att.generals);
        att.generals -= report.generals_lost;
        report.carriers_lost = att.carriers.min((lost[1] + 200) / 1000);
        att.carriers -= report.carriers_lost;

        let def_lost: Pools = std::array::from_fn(|i| (def_start[i] - d[i]) / 3);
        // Soldiers and heavy cruisers are shared with the allies in
        // proportion to what each put in; the drafted soldiers' share is
        // charged to nobody (verified, issue #8).
        let soldiers_lost = muldiv(def_lost[0], def.soldiers, def_start[0]);
        let cruisers_lost = muldiv(def_lost[2], def.heavy_cruisers, def_start[2]);
        def.soldiers -= soldiers_lost;
        def.heavy_cruisers -= cruisers_lost;
        def.defense_stations -= def_lost[1];
        def.light_cruisers -= def_lost[3];
        report.defender_lost = Forces {
            soldiers: soldiers_lost,
            fighters: def_lost[1],
            heavy_cruisers: cruisers_lost,
            light_cruisers: def_lost[3],
        };
    }
    for (i, soldiers, heavy_cruisers) in allies {
        let ally = &mut empires[i];
        let soldiers_lost = muldiv(report_lost(&def_start, &d, 0), soldiers, def_start[0]);
        let heavy_cruisers_lost =
            muldiv(report_lost(&def_start, &d, 2), heavy_cruisers, def_start[2]);
        ally.soldiers -= soldiers_lost;
        ally.heavy_cruisers -= heavy_cruisers_lost;
        if score < 0 {
            ally.army_effectiveness = clamp_percent(i32::from(ally.army_effectiveness) - 1);
        }
        report.allies.push(AllyHelp {
            ally: ally.number,
            soldiers,
            heavy_cruisers,
            soldiers_lost,
            heavy_cruisers_lost,
        });
    }
    report
}

fn report_lost(start: &Pools, end: &Pools, i: usize) -> i32 {
    (start[i] - end[i]) / 3
}

/// What a guerilla ambush did (`545d:0000`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ambush {
    /// > 0: success, the attacker stays anonymous.
    pub result: i32,
    pub attacker_lost: i32,
    pub defender_lost: i32,
    /// "Riots break out in your opponent's empire due to your ambush."
    pub riots: bool,
}

/// The guerilla ambush: `sent` soldiers, withdrawing after
/// `withdraw_after` are lost. The attack must have been begun.
// RE-CHECK(formula): read from the disassembly, not tested [orig 545d:0000]
pub fn ambush(
    attacker: &mut Empire,
    defender: &mut Empire,
    sent: i32,
    withdraw_after: i32,
    rng: &mut Rng,
) -> Ambush {
    let r = |rng: &mut Rng, n: i32| rng.rnd(n.min(30_000));
    let (a0, d0) = (sent, defender.soldiers);
    let floor = sent - withdraw_after;
    let (mut a, mut d) = (a0, d0);
    let mut round = 0;
    while a > floor && d > 0 && round < 78 {
        if r(rng, a) < r(rng, d) {
            a -= d / 300 + 1;
        }
        if r(rng, a) < r(rng, a) {
            a -= a / 500 + 1;
        }
        if r(rng, d) < r(rng, a) {
            d -= a / 100 + 1;
        }
        round += 1;
    }
    let (a, d) = (a.max(0), d.max(0));
    let result = i32::from(a > floor) - i32::from(a < floor) - i32::from(d > 0);
    let attacker_lost = (a0 - a).min(attacker.soldiers);
    attacker.soldiers -= attacker_lost;
    attacker.attacks += 1;
    let defender_lost = ((d0 - d) / 3).min(defender.soldiers);
    defender.soldiers -= defender_lost;
    let mut riots = false;
    if result > 0 {
        attacker.score += 10;
        attacker.army_effectiveness = clamp_percent(i32::from(attacker.army_effectiveness) - 10);
        defender.army_effectiveness = clamp_percent(i32::from(defender.army_effectiveness) - 5);
        if defender.violence < 7 && rng.rnd(2) == 0 {
            defender.violence_up();
            riots = true;
        }
    } else {
        attacker.army_effectiveness =
            clamp_percent(i32::from(attacker.army_effectiveness) + 2 * result);
        attacker.score = (attacker.score - (rng.rnd(200) + 220 - 40 * result)).max(0);
    }
    Ambush {
        result,
        attacker_lost,
        defender_lost,
        riots,
    }
}

/// A nuclear bomb (`5c5b:060b`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nuke {
    /// "Your bomb was booby-trapped": the attacker was hit.
    pub booby_trapped: bool,
    pub planets: i32,
}

/// The nuclear offensive: needs [`weapon::NUCLEAR_BOMB`]. The attack must
/// have been begun.
// RE-CHECK(formula): read from the disassembly, not tested [orig 5c5b:060b]
pub fn nuke(
    attacker: &mut Empire,
    target: &mut Empire,
    galaxy: &mut Galaxy,
    rng: &mut Rng,
) -> Nuke {
    attacker.weapons &= !weapon::NUCLEAR_BOMB;
    attacker.attacks += 1;
    let power = i32::from(galaxy.nuclear_power);
    if galaxy.nuclear_power > 50 {
        galaxy.nuclear_power -= 30;
    }
    let k0 = 100 / i32::from(galaxy.nuclear_divisor.max(1)) + 1;
    if galaxy.nuclear_divisor > 3 {
        galaxy.nuclear_divisor -= 1;
    }
    let booby_trapped = rng.rnd(33) == 0;
    let victim = if booby_trapped {
        &mut *attacker
    } else {
        &mut *target
    };
    let total = victim.planets.total();
    let k = (k0..100).find(|k| total / k <= power).unwrap_or(99).max(1);
    let mut destroyed = 0;
    for (_, group) in victim.planets.iter_mut() {
        let loss = group.count / k;
        group.count -= loss;
        destroyed += loss;
    }
    if !booby_trapped {
        // Always traced to the attacker.
        attacker.coordinator_favor /= 2;
    }
    Nuke {
        booby_trapped,
        planets: destroyed,
    }
}

/// A barrel of chemicals (`5c5b:0f19`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chemicals {
    /// "Your opponent sent N agents to sabotage your weapon.": the
    /// attacker's own people died.
    pub sabotaged: bool,
    /// Millions killed.
    pub killed: i32,
}

/// Chemical warfare: needs [`weapon::CHEMICALS`]; accepting the
/// Coordinator's warning costs all of the attacker's favor. The attack must
/// have been begun.
// RE-CHECK(formula): read from the disassembly, not tested [orig 5c5b:0f19]
pub fn chemicals(attacker: &mut Empire, target: &mut Empire, rng: &mut Rng) -> Chemicals {
    attacker.coordinator_favor = 0;
    attacker.weapons &= !weapon::CHEMICALS;
    attacker.attacks += 1;
    let sabotaged = rng.rnd(10) == 0 && target.agents > 0;
    let victim = if sabotaged { attacker } else { target };
    let killed = victim.population / 2;
    victim.population -= killed;
    Chemicals { sabotaged, killed }
}

/// The psionic bomb (`5c5b:1862`): needs [`weapon::PSIONIC_BOMB`]; the
/// target falls "UNDER COUP" with no army effectiveness left. The attack
/// must have been begun.
pub fn psionic(attacker: &mut Empire, target: &mut Empire) {
    attacker.weapons &= !weapon::PSIONIC_BOMB;
    attacker.attacks += 1;
    target.violence = 7;
    target.army_effectiveness = 0;
    attacker.coordinator_favor /= 2;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;
    use crate::treaty::PendingAction;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    fn empires(n: usize) -> Vec<Empire> {
        (0..n)
            .map(|i| {
                let mut e = samples::turn5();
                e.number = i;
                e.turn = 5;
                e
            })
            .collect()
    }

    #[test]
    fn the_treaty_rules_of_issue_6() {
        let mut e = empires(2);
        let custom = Treaty {
            days_left: 14,
            kind: TreatyKind::Custom,
            ..Treaty::default()
        };
        e[0].treaties[1] = custom;
        e[1].treaties[0] = custom;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::Allied));
        // Broken, but not yet seen by the partner: still refused.
        e[1].treaties[0].pending = PendingAction::Broken;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::Allied));
        // After the partner's turn, both entries are cleared: no question.
        e[1].treaties[0] = Treaty::default();
        let permission = may_attack(&e[0], &e[1]).unwrap();
        assert!(!permission.ask_continue && permission.treaty.is_none());
        // A treaty that ran out asks.
        e[1].treaties[0] = Treaty {
            days_left: 0,
            ..custom
        };
        assert!(may_attack(&e[0], &e[1]).unwrap().ask_continue);
        e[1].treaties[0].kind = TreatyKind::NeutralityPeace;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::Neutrality));
    }

    #[test]
    fn protection_and_collapse() {
        let mut e = empires(2);
        e[1].turn = -1;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::Protected));
        e[1].turn = 3;
        e[1].population = 0;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::Collapsed));
        e[1].population = 100;
        // A protected attacker needs 200 stations, soldiers and planets.
        e[0].turn = -4;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::NeedDefense));
        e[0].defense_stations = 200;
        assert_eq!(may_attack(&e[0], &e[1]), Err(Refusal::NeedSoldiers));
        e[0].soldiers = 200;
        assert!(may_attack(&e[0], &e[1]).unwrap().void_protection);
        let (a, b) = pair_mut(&mut e, 0, 1);
        begin(a, b);
        assert_eq!(a.turn, 0);
    }

    #[test]
    fn an_attack_ends_every_treaty() {
        let mut e = empires(2);
        let old = Treaty {
            days_left: 0,
            kind: TreatyKind::FreeTrade,
            ..Treaty::default()
        };
        e[0].treaties[1] = old;
        e[1].treaties[0] = old;
        let (a, b) = pair_mut(&mut e, 0, 1);
        begin(a, b);
        assert_eq!(e[0].treaties[1], Treaty::default());
        assert_eq!(e[1].treaties[0], Treaty::default());
    }

    #[test]
    fn generals_and_carriers_lead_the_army() {
        let mut e = empires(1);
        e[0].soldiers = 1_000;
        e[0].generals = 7;
        e[0].fighters = 900;
        e[0].carriers = 4;
        let (max, short_generals, short_carriers) = max_forces(&e[0]);
        assert_eq!((max.soldiers, max.fighters), (350, 400));
        assert!(short_generals && short_carriers);
        e[0].weapons |= weapon::MOTHERSHIP;
        assert_eq!(max_forces(&e[0]).0.fighters, 900);
    }

    #[test]
    fn allies_help_and_share_the_losses_as_in_issue_8() {
        // Defender 459 soldiers and 114 heavy cruisers, 1103 M people at a
        // 5 % draft; the ally (200 soldiers, 56 heavy cruisers) has a
        // Custom Treaty 50 % / 10 % with it.
        let mut e = empires(3);
        let (attacker, defender, ally) = (0, 1, 2);
        e[defender].soldiers = 459;
        e[defender].heavy_cruisers = 114;
        e[defender].population = 1_103;
        e[ally].soldiers = 200;
        e[ally].heavy_cruisers = 56;
        let pact = Treaty {
            days_left: 14,
            kind: TreatyKind::Custom,
            soldiers_percent: 50,
            cruisers_percent: 10,
            ..Treaty::default()
        };
        e[ally].treaties[defender] = pact;
        e[defender].treaties[ally] = pact;
        e[attacker].soldiers = 300;
        e[attacker].fighters = 300;
        e[attacker].light_cruisers = 50;
        e[attacker].heavy_cruisers = 40;
        let sent = Forces {
            soldiers: 300,
            fighters: 300,
            heavy_cruisers: 40,
            light_cruisers: 50,
        };
        let report = invade(&mut e, attacker, defender, sent, &mut Rng::new(8, 8));
        assert_eq!(report.drafted, 55);
        assert_eq!(e[defender].population, 1_103 - 5);
        let help = report.allies[0];
        assert_eq!((help.soldiers, help.heavy_cruisers), (100, 0));
        // The ally's and defender's shares of the soldiers lost.
        let pool = 459 + 55 + 100;
        let lost = help.soldiers_lost * pool / 100;
        assert!(lost <= pool / 3);
        assert_eq!(e[ally].soldiers, 200 - help.soldiers_lost);
        assert_eq!(e[defender].soldiers, 459 - report.defender_lost.soldiers);
        if report.score < 0 {
            assert_eq!(e[ally].army_effectiveness, 99);
        }
    }

    #[test]
    fn the_loss_sharing_numbers_of_issue_8() {
        // 614 soldiers in the pool, 204 lost: the ally pays 33, the
        // defender 152, the drafted 19 nobody.
        assert_eq!(muldiv(204, 100, 614), 33);
        assert_eq!(muldiv(204, 459, 614), 152);
    }

    #[test]
    fn an_overwhelming_invasion_captures_planets_and_credits() {
        let mut e = empires(2);
        e[0].soldiers = 50_000;
        e[0].fighters = 50_000;
        e[0].heavy_cruisers = 10_000;
        e[0].light_cruisers = 10_000;
        e[1].money = 90_000;
        let planets_before = e[1].planets.total();
        let sent = Forces {
            soldiers: 50_000,
            fighters: 50_000,
            heavy_cruisers: 10_000,
            light_cruisers: 10_000,
        };
        let report = invade(&mut e, 0, 1, sent, &mut Rng::new(1, 1));
        assert!(report.won(), "{report:?}");
        let taken = report.planets_taken();
        assert!(taken > 0);
        assert_eq!(e[1].planets.total(), planets_before - taken);
        assert_eq!(e[0].planets.total(), 357 + taken);
        assert_eq!(e[1].money, 90_000 - report.credits);
        assert!(e[0].score > 1092);
    }

    #[test]
    fn a_hopeless_invasion_is_repelled() {
        let mut e = empires(2);
        e[0].soldiers = 10;
        e[1].soldiers = 50_000;
        e[1].defense_stations = 50_000;
        let sent = Forces {
            soldiers: 10,
            ..Forces::default()
        };
        let report = invade(&mut e, 0, 1, sent, &mut Rng::new(2, 2));
        assert!(!report.won());
        assert_eq!(report.planets_taken(), 0);
        assert!(e[0].score < 1092);
    }

    #[test]
    fn same_seed_same_battle() {
        let run = || {
            let mut e = empires(2);
            e[0].soldiers = 3_000;
            e[0].fighters = 2_000;
            let sent = Forces {
                soldiers: 3_000,
                fighters: 2_000,
                ..Forces::default()
            };
            let report = invade(&mut e, 0, 1, sent, &mut Rng::new(77, 0));
            (report, e)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn a_guerilla_ambush_with_many_soldiers_succeeds() {
        let mut e = empires(2);
        e[0].soldiers = 20_000;
        e[1].soldiers = 300;
        let (a, b) = pair_mut(&mut e, 0, 1);
        let report = ambush(a, b, 20_000, 5_000, &mut Rng::new(4, 4));
        assert_eq!(report.result, 1);
        assert_eq!(a.score, 1102);
        assert_eq!(a.attacks, 1);
        assert_eq!(b.soldiers, 300 - report.defender_lost);
        assert_eq!(a.soldiers, 20_000 - report.attacker_lost);
    }

    #[test]
    fn a_nuclear_bomb_destroys_a_sixth_with_the_defaults() {
        let mut e = empires(2);
        let mut g = galaxy();
        e[0].weapons = weapon::NUCLEAR_BOMB;
        e[0].coordinator_favor = 40;
        let mut seed = 0;
        let report = loop {
            let mut trial = e.clone();
            let mut g2 = g.clone();
            let (a, b) = pair_mut(&mut trial, 0, 1);
            let r = nuke(a, b, &mut g2, &mut Rng::new(seed, 0));
            if !r.booby_trapped {
                e = trial;
                g = g2;
                break r;
            }
            seed += 1;
        };
        // k0 = 100 / 20 + 1 = 6; 357 / 6 <= 300.
        let sixth: i32 = samples::turn5()
            .planets
            .iter()
            .map(|(_, g)| g.count / 6)
            .sum();
        assert_eq!(report.planets, sixth);
        assert_eq!(e[1].planets.total(), 357 - sixth);
        assert_eq!(e[0].weapons, 0);
        assert_eq!(e[0].coordinator_favor, 20);
        assert_eq!((g.nuclear_power, g.nuclear_divisor), (270, 19));
    }

    #[test]
    fn chemicals_and_psionics() {
        let mut e = empires(2);
        e[0].coordinator_favor = 30;
        e[1].agents = 0;
        let (a, b) = pair_mut(&mut e, 0, 1);
        let report = chemicals(a, b, &mut Rng::new(0, 0));
        assert!(!report.sabotaged);
        assert_eq!((report.killed, b.population), (509, 510));
        assert_eq!(a.coordinator_favor, 0);
        psionic(a, b);
        assert_eq!((b.violence, b.army_effectiveness), (7, 0));
    }
}
