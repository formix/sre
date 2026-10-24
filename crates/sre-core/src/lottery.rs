//! The Super Daily Lottery (`55e6:0713`, the draw in `5680:1213`;
//! `docs/game/maintenance.md`). Tickets bought today are drawn in the next
//! daily maintenance.
//!
//! Not yet: the instant "Pick-5 Lottery" of the session start
//! (`55e6:001d`).

use crate::empire::Empire;
use crate::error::RuleError;
use crate::galaxy::Galaxy;
use crate::money::{self, LIMIT};
use crate::rng::Rng;

pub const TICKET_PRICE: i32 = 10_000;
/// Tickets an empire may hold for one draw (100 under protection).
pub const MAX_PER_EMPIRE: i32 = 2_000;
pub const MAX_PER_EMPIRE_PROTECTED: i32 = 100;
/// Tickets the whole galaxy may hold for one draw.
pub const MAX_PER_GALAXY: i32 = 32_000;

/// The prize of a draw with this many tickets (`55e6:0000`).
pub fn jackpot(tickets: i32) -> i32 {
    tickets.max(0) * 11_000 + 3_000_000
}

/// The most tickets the empire can buy now (`55e6:0713`).
// RE-CHECK(formula): the galaxy's 32000 is read from an offset Ghidra shows
// as a string address (0x7cf9 + 7) [orig 55e6:0713]
pub fn max_tickets(empire: &Empire, galaxy: &Galaxy) -> i32 {
    let mut max = empire.money / TICKET_PRICE;
    max = max.min(MAX_PER_GALAXY - galaxy.lottery_tickets);
    max = max.min(MAX_PER_EMPIRE - empire.lottery_tickets);
    if empire.turn < 0 {
        max = max.min(MAX_PER_EMPIRE_PROTECTED - empire.lottery_tickets);
    }
    max.max(0)
}

pub fn buy_tickets(empire: &mut Empire, galaxy: &mut Galaxy, count: i32) -> Result<(), RuleError> {
    let max = max_tickets(empire, galaxy);
    if !(0..=max).contains(&count) {
        return Err(RuleError::InvalidAmount { max });
    }
    empire.money = money::debit(empire.money, count * TICKET_PRICE);
    empire.lottery_tickets += count;
    galaxy.lottery_tickets += count;
    Ok(())
}

/// The draw of the daily maintenance (`5680:1213`): one ticket wins, each
/// with the same chance. The winner's prize goes to the bank, or to money
/// when the bank is full. Every empire's tickets are used up.
pub fn draw(galaxy: &mut Galaxy, empires: &mut [Empire], rng: &mut Rng) -> Option<(usize, i32)> {
    let tickets = galaxy.lottery_tickets;
    let mut winning = if tickets > 0 { rng.rnd(tickets) } else { -1 };
    let mut result = None;
    for empire in empires.iter_mut() {
        if winning >= 0 && empire.lottery_tickets > winning {
            let prize = jackpot(tickets);
            if empire.bank < LIMIT {
                empire.bank = money::credit(empire.bank, prize);
            } else {
                empire.money = money::credit(empire.money, prize);
            }
            result = Some((empire.number, prize));
        }
        winning -= empire.lottery_tickets;
        empire.lottery_tickets = 0;
    }
    // RE-CHECK(flow): the tickets sold and the last winner are assumed to
    // be reset for the next day [orig 5680:1213]
    galaxy.lottery_tickets = 0;
    galaxy.lottery_winner = result.map(|(slot, _)| slot);
    galaxy.lottery_prize = result.map_or(0, |(_, prize)| prize);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    #[test]
    fn ticket_limits() {
        let mut empire = samples::turn5();
        let mut g = galaxy();
        empire.money = 5_000_000;
        // Under protection: 100 a day.
        assert_eq!(max_tickets(&empire, &g), 100);
        empire.turn = 3;
        assert_eq!(max_tickets(&empire, &g), 500);
        empire.money = 100_000_000;
        assert_eq!(max_tickets(&empire, &g), 2_000);
        g.lottery_tickets = 31_990;
        assert_eq!(max_tickets(&empire, &g), 10);
        buy_tickets(&mut empire, &mut g, 10).unwrap();
        assert_eq!((empire.lottery_tickets, g.lottery_tickets), (10, 32_000));
        assert_eq!(empire.money, 100_000_000 - 100_000);
        assert_eq!(
            buy_tickets(&mut empire, &mut g, 1),
            Err(RuleError::InvalidAmount { max: 0 })
        );
    }

    #[test]
    fn one_ticket_wins_the_jackpot() {
        let mut g = galaxy();
        let mut empires = vec![samples::turn5(), samples::turn5()];
        empires[1].number = 4;
        empires[0].lottery_tickets = 3;
        empires[1].lottery_tickets = 7;
        g.lottery_tickets = 10;
        let mut wins = [0, 0];
        for seed in 0..200 {
            let mut g = g.clone();
            let mut e = empires.clone();
            let (slot, prize) = draw(&mut g, &mut e, &mut Rng::new(seed, 0)).unwrap();
            assert_eq!(prize, 10 * 11_000 + 3_000_000);
            let winner = if slot == 0 { 0 } else { 1 };
            wins[winner] += 1;
            assert_eq!(e[winner].bank, prize);
            assert!(e.iter().all(|e| e.lottery_tickets == 0));
            assert_eq!((g.lottery_tickets, g.lottery_winner), (0, Some(slot)));
        }
        // 3 tickets against 7.
        assert!(wins[0] > 30 && wins[1] > 100, "{wins:?}");
        let _ = &mut g;
    }

    #[test]
    fn no_tickets_no_winner() {
        let mut g = galaxy();
        g.lottery_winner = Some(2);
        let mut empires = vec![samples::turn5()];
        assert_eq!(draw(&mut g, &mut empires, &mut Rng::new(0, 0)), None);
        assert_eq!(g.lottery_winner, None);
    }

    #[test]
    fn a_full_bank_pays_into_money() {
        let mut g = galaxy();
        g.lottery_tickets = 1;
        let mut empires = vec![samples::turn5()];
        empires[0].lottery_tickets = 1;
        empires[0].bank = LIMIT;
        draw(&mut g, &mut empires, &mut Rng::new(0, 0)).unwrap();
        assert_eq!(empires[0].money, 3_011_000);
    }
}
