//! Investments: bonds (`docs/game/bank.md`, "Investments"). A bond pays a
//! fixed amount at maturity; it "crashes" only when its issuer cannot pay.
//! The issuer is the Galactic Treasury, or an empire offering its own
//! bonds ([`BondOffer`]).

use crate::empire::{BondOffer, Empire};
use crate::error::RuleError;
use crate::galaxy::Galaxy;
use crate::money::LIMIT;
use crate::notice::{Notice, NoticeKind};
use crate::planets::PlanetType;
use crate::spending::{self, Item};

pub const TREASURY_PRICE: i32 = 8_500;
pub const TREASURY_PAYOUT: i32 = 10_000;
pub const TREASURY_MAX: i32 = 200_000;
pub const TREASURY_HOURS: i16 = 1;

/// The limits of a player's bond offer (`1719:0b7d`).
pub const MAX_PRICE: i32 = 1_000_000;
pub const MAX_PAYOUT: i32 = 2_000_000;
pub const MAX_TURNS: i16 = 100;
pub const MAX_HOURS: i16 = 240;
pub const MAX_OUTSTANDING: i16 = 1_000;

const SECONDS_PER_HOUR: i64 = 3_600;

/// Who pays a bond back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issuer {
    /// The Galactic Treasury: always pays in full.
    Treasury,
    /// An empire, by slot.
    Empire(usize),
    /// The issuing empire is gone (`4c47:284e` zeroes the payout): the bond
    /// crashes.
    Gone,
    /// Already paid by its issuer; part of the payout waits for room in
    /// the holder's bank and money ("re-invested").
    Settled,
}

/// One purchase of bonds, held until maturity (the original's `0x6A`-byte
/// record in the timed queue, class `4c47:2773`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bond {
    /// `+0x02`: the holder, by slot.
    pub holder: usize,
    /// `+0x68`
    pub issuer: Issuer,
    /// `+0x18`: the issuer's name for its bonds; empty for the Treasury's.
    pub name: String,
    /// Bonds in this purchase.
    // RE-CHECK(field): the original's record may hold one bond; the remake
    // keeps one record per purchase and its count [orig 4c47:2773]
    pub count: i32,
    /// `+0x10`: still to pay.
    pub payout: i32,
    /// `+0x0C`: due no earlier than this time.
    pub due_time: i64,
    /// `+0x66`: due no earlier than this turn of the holder.
    pub due_turn: i16,
}

impl Bond {
    /// "Hours" column of the investment list: `(due - now + 1800) / 3600`.
    pub fn hours_left(&self, now: i64) -> i64 {
        ((self.due_time - now + SECONDS_PER_HOUR / 2) / SECONDS_PER_HOUR).max(0)
    }

    /// Due when the time is reached and the holder has played enough turns,
    /// "whichever is later" (`4c47:298d`).
    pub fn is_due(&self, holder: &Empire, now: i64) -> bool {
        now >= self.due_time && holder.turn >= self.due_turn
    }
}

/// The turns before a Treasury bond matures (`1719:000a`): half the steps
/// of the bank rate from 8.5 to 10 million, at least 5.
pub fn treasury_turns(galaxy: &Galaxy) -> i16 {
    let per_day = i64::from(galaxy.settings.turns_per_interval.max(1)) * 100;
    let rate = i64::from(galaxy.interest_rate);
    let mut x: i64 = 8_500_000;
    let mut n = 0;
    while n < 200 && x < 10_000_000 {
        x += x / per_day * rate;
        n += 1;
    }
    (n / 2).max(5) as i16
}

pub fn treasury_max(empire: &Empire) -> i32 {
    (empire.money / TREASURY_PRICE).clamp(0, TREASURY_MAX)
}

/// Buys Galactic Treasury Bonds.
pub fn buy_treasury(
    holder: &mut Empire,
    galaxy: &Galaxy,
    count: i32,
    now: i64,
) -> Result<Bond, RuleError> {
    let max = treasury_max(holder);
    if !(1..=max).contains(&count) {
        return Err(RuleError::InvalidAmount { max });
    }
    holder.money -= count * TREASURY_PRICE;
    Ok(Bond {
        holder: holder.number,
        issuer: Issuer::Treasury,
        name: String::new(),
        count,
        payout: count * TREASURY_PAYOUT,
        due_time: now + i64::from(TREASURY_HOURS) * SECONDS_PER_HOUR,
        due_turn: holder.turn + treasury_turns(galaxy),
    })
}

/// An empire's offer as first configured (`1719:0b7d`): 8,500 for 10,000,
/// after 10 turns and 1 hour, one outstanding at most.
pub fn first_offer(name: String) -> BondOffer {
    BondOffer {
        name,
        outstanding: 0,
        max_outstanding: 1,
        price: 8_500,
        payout: 10_000,
        hours: 1,
        turns: 10,
    }
}

/// Why an offer is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferError {
    OutOfRange,
    /// "You have specified 0 for both turns and hours."
    NoMaturity,
    /// "The Galactic Coordinator does not permit you to create such a bond.
    /// It thinks your bonds are too profitable."
    TooProfitable,
}

/// The checks of the bond configuration (`1719:0b7d`, `1719:0f58`).
pub fn check_offer(offer: &BondOffer) -> Result<(), OfferError> {
    let in_range = (1..=MAX_PRICE).contains(&offer.price)
        && (0..=MAX_PAYOUT).contains(&offer.payout)
        && (0..=MAX_TURNS).contains(&offer.turns)
        && (0..=MAX_HOURS).contains(&offer.hours)
        && (1..=MAX_OUTSTANDING).contains(&offer.max_outstanding);
    if !in_range {
        return Err(OfferError::OutOfRange);
    }
    if offer.turns == 0 && offer.hours == 0 {
        return Err(OfferError::NoMaturity);
    }
    let span = 3 * i32::from(offer.turns) + i32::from(offer.hours);
    if (offer.payout - offer.price) / span * 30 > offer.price {
        return Err(OfferError::TooProfitable);
    }
    Ok(())
}

/// The empires whose bonds `buyer` can buy: offering, with bonds left.
pub fn sellers(empires: &[Empire], buyer: usize) -> impl Iterator<Item = &Empire> {
    empires.iter().filter(move |e| {
        e.number != buyer && e.bonds.price > 0 && e.bonds.outstanding < e.bonds.max_outstanding
    })
}

pub fn max_from(buyer: &Empire, issuer: &Empire) -> i32 {
    let offer = &issuer.bonds;
    if offer.price <= 0 {
        return 0;
    }
    (buyer.money / offer.price)
        .min(i32::from(offer.max_outstanding - offer.outstanding))
        .max(0)
}

/// Bonds bought from another empire (`1719:0394`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Purchase {
    /// `None` when not even one bond could be bought.
    pub bond: Option<Bond>,
    /// "Your financial team could only acquire N bonds at this time.": the
    /// issuer's money and bank could not take the whole price.
    pub short: bool,
}

pub fn buy_from(
    buyer: &mut Empire,
    issuer: &mut Empire,
    count: i32,
    now: i64,
) -> Result<Purchase, RuleError> {
    let max = max_from(buyer, issuer);
    if !(1..=max).contains(&count) {
        return Err(RuleError::InvalidAmount { max });
    }
    let offer = issuer.bonds.clone();
    let price = i64::from(offer.price);
    let room = i64::from((LIMIT - issuer.money).max(0)) + i64::from((LIMIT - issuer.bank).max(0));
    let mut count = i64::from(count);
    let short = count * price > room;
    if short {
        count = room / price;
    }
    if count == 0 {
        return Ok(Purchase { bond: None, short });
    }
    let total = count * price;
    let to_money = total.min(i64::from((LIMIT - issuer.money).max(0)));
    issuer.money += to_money as i32;
    issuer.bank += (total - to_money) as i32;
    buyer.money -= total as i32;
    let count = count as i32;
    issuer.bonds.outstanding += count as i16;
    Ok(Purchase {
        bond: Some(Bond {
            holder: buyer.number,
            issuer: Issuer::Empire(issuer.number),
            name: offer.name,
            count,
            payout: count * offer.payout,
            due_time: now + i64::from(offer.hours) * SECONDS_PER_HOUR,
            due_turn: buyer.turn + offer.turns,
        }),
        short,
    })
}

/// An issuer pays `amount` (`4c47:3bc9`): from money, then the bank, then
/// by selling assets at a third of their price, round by round while
/// something is left to sell. Returns what it paid and whether assets were
/// sold.
// RE-CHECK(flow): the round-by-round sale order and amounts are read from
// the disassembly, not tested [orig 4c47:3bc9]
fn issuer_pays(issuer: &mut Empire, galaxy: &mut Galaxy, amount: i32) -> (i32, bool) {
    let mut paid = 0;
    let take = |issuer: &mut Empire, paid: &mut i32| {
        let from_money = (amount - *paid).min(issuer.money.max(0));
        issuer.money -= from_money;
        *paid += from_money;
    };
    take(issuer, &mut paid);
    if paid < amount && issuer.bank > 0 {
        let from_bank = (amount - paid).min(issuer.bank);
        issuer.bank -= from_bank;
        paid += from_bank;
    }
    let mut assets_sold = false;
    while paid < amount {
        let before = issuer.money;
        for (item, chunk) in [
            (Item::Soldiers, 100),
            (Item::Fighters, 100),
            (Item::DefenseStations, 100),
            (Item::Generals, 10),
            (Item::HeavyCruisers, 100),
            (Item::Carriers, 10),
            (Item::Agents, 10),
        ] {
            let price = spending::sell_price(item, issuer, galaxy);
            let stock = match item {
                Item::Soldiers => &mut issuer.soldiers,
                Item::Fighters => &mut issuer.fighters,
                Item::DefenseStations => &mut issuer.defense_stations,
                Item::Generals => &mut issuer.generals,
                Item::HeavyCruisers => &mut issuer.heavy_cruisers,
                Item::Carriers => &mut issuer.carriers,
                _ => &mut issuer.agents,
            };
            if *stock > chunk {
                *stock -= chunk;
                issuer.money = issuer.money.saturating_add(chunk * price);
            }
        }
        if issuer.food > 100 {
            issuer.food -= 100;
            issuer.money = issuer.money.saturating_add(200);
        }
        if issuer.population > 10 {
            issuer.population -= 10;
            issuer.money = issuer.money.saturating_add(100);
        }
        let planet_price = spending::sell_price(Item::Planets, issuer, galaxy);
        for planet_type in PlanetType::ALL {
            if issuer.planets.count(planet_type) > 1 {
                issuer.planets[planet_type].count -= 1;
                // RE-CHECK(flow): the planets sold are assumed to go back
                // to the market [orig 4c47:3bc9]
                galaxy.planets_market += 1;
                issuer.money = issuer.money.saturating_add(planet_price);
            }
        }
        if issuer.money == before {
            break;
        }
        assets_sold = true;
        take(issuer, &mut paid);
    }
    (paid, assets_sold)
}

/// What a matured bond gave its holder (`4c47:2c42`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// "Your <bonds> have returned your investment, giving you N credits in
    /// the bank."
    Returned(i32),
    /// "Your <bonds> have crashed, giving you only N credits in the bank."
    Crashed(i32),
    /// "Your <bonds> have crashed!"
    Lost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matured {
    /// The bonds' name; empty for Galactic Treasury Bonds.
    pub name: String,
    pub outcome: Outcome,
    /// "N credits have been re-invested because your bank was full.":
    /// kept in the record and paid on a later turn.
    pub reinvested: i32,
}

/// The holder is credited into the bank, then money, never above
/// 2,000,000,000 each. Returns what did not fit.
fn credit(holder: &mut Empire, amount: i32) -> (i32, i32) {
    let to_bank = amount.min((LIMIT - holder.bank).max(0));
    holder.bank += to_bank;
    let to_money = (amount - to_bank).min((LIMIT - holder.money).max(0));
    holder.money += to_money;
    (to_bank + to_money, amount - to_bank - to_money)
}

/// Two distinct elements of a slice, mutably.
fn pair_mut<T>(items: &mut [T], a: usize, b: usize) -> (&mut T, &mut T) {
    assert_ne!(a, b);
    if a < b {
        let (left, right) = items.split_at_mut(b);
        (&mut left[a], &mut right[0])
    } else {
        let (left, right) = items.split_at_mut(a);
        (&mut right[0], &mut left[b])
    }
}

/// Turn step 5 (`4c47:32f1`): the holder's due bonds are paid. `holder` is
/// an index in `empires`; issuers are found there by slot. Issuers that
/// paid are sent a [`Notice`].
pub fn mature(
    empires: &mut [Empire],
    holder: usize,
    galaxy: &mut Galaxy,
    bonds: &mut Vec<Bond>,
    notices: &mut Vec<Notice>,
    now: i64,
) -> Vec<Matured> {
    let slot = empires[holder].number;
    let mut results = Vec::new();
    let mut kept = Vec::with_capacity(bonds.len());
    for mut bond in std::mem::take(bonds) {
        if bond.holder != slot || !bond.is_due(&empires[holder], now) {
            kept.push(bond);
            continue;
        }
        let owed = bond.payout;
        let paid = match bond.issuer {
            Issuer::Treasury | Issuer::Settled => owed,
            Issuer::Gone => 0,
            Issuer::Empire(issuer_slot) => {
                match empires.iter().position(|e| e.number == issuer_slot) {
                    Some(i) if i != holder => {
                        let (_, issuer) = pair_mut(empires, holder, i);
                        let (paid, assets_sold) = issuer_pays(issuer, galaxy, owed);
                        issuer.bonds.outstanding =
                            (i32::from(issuer.bonds.outstanding) - bond.count).max(0) as i16;
                        if paid > 0 {
                            notices.push(Notice {
                                recipient: issuer_slot,
                                time: now,
                                kind: NoticeKind::BondPayoff {
                                    credits: paid,
                                    assets_sold,
                                },
                            });
                        }
                        paid
                    }
                    _ => 0,
                }
            }
        };
        let (credited, left) = credit(&mut empires[holder], paid);
        let outcome = if paid == 0 {
            Outcome::Lost
        } else if paid < owed {
            Outcome::Crashed(credited)
        } else {
            Outcome::Returned(credited)
        };
        results.push(Matured {
            name: bond.name.clone(),
            outcome,
            reinvested: left,
        });
        if left > 0 {
            bond.issuer = Issuer::Settled;
            bond.payout = left;
            kept.push(bond);
        }
    }
    *bonds = kept;
    results
}

/// An empire leaves the galaxy: its bonds are dropped, and the bonds it
/// issued will crash.
pub fn forget_empire(slot: usize, bonds: &mut Vec<Bond>, empires: &mut [Empire]) {
    for bond in bonds.iter().filter(|b| b.holder == slot) {
        if let Issuer::Empire(issuer) = bond.issuer
            && let Some(issuer) = empires.iter_mut().find(|e| e.number == issuer)
        {
            issuer.bonds.outstanding =
                (i32::from(issuer.bonds.outstanding) - bond.count).max(0) as i16;
        }
    }
    bonds.retain(|b| b.holder != slot);
    for bond in bonds.iter_mut() {
        if bond.issuer == Issuer::Empire(slot) {
            bond.issuer = Issuer::Gone;
            bond.payout = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    const NOW: i64 = 1_000_000;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    fn two_empires() -> Vec<Empire> {
        let mut holder = samples::turn5();
        holder.money = 1_000_000;
        let mut issuer = samples::turn5();
        issuer.number = 3;
        issuer.name = "Issuer".into();
        issuer.money = 0;
        issuer.bonds = first_offer("Issuer Bonds".into());
        issuer.bonds.max_outstanding = 50;
        vec![holder, issuer]
    }

    #[test]
    fn treasury_bonds_mature_after_14_turns_by_default() {
        let mut g = galaxy();
        assert_eq!(treasury_turns(&g), 14);
        g.interest_rate = 0;
        assert_eq!(treasury_turns(&g), 100);
        g.interest_rate = 50;
        assert_eq!(treasury_turns(&g), 5);
    }

    #[test]
    fn treasury_bonds_pay_10000_for_8500() {
        let mut empires = two_empires();
        let mut g = galaxy();
        let bond = buy_treasury(&mut empires[0], &g, 10, NOW).unwrap();
        assert_eq!(empires[0].money, 1_000_000 - 85_000);
        assert_eq!((bond.payout, bond.due_turn), (100_000, -15 + 14));
        assert_eq!(bond.hours_left(NOW), 1);
        let mut bonds = vec![bond];
        let mut notices = Vec::new();

        // Not due: an hour has passed but not the turns.
        assert!(
            mature(
                &mut empires,
                0,
                &mut g,
                &mut bonds,
                &mut notices,
                NOW + 3_600
            )
            .is_empty()
        );
        empires[0].turn = -1;
        // Turns passed, but not the hour.
        assert!(mature(&mut empires, 0, &mut g, &mut bonds, &mut notices, NOW + 10).is_empty());
        let results = mature(
            &mut empires,
            0,
            &mut g,
            &mut bonds,
            &mut notices,
            NOW + 3_600,
        );
        assert_eq!(
            results,
            [Matured {
                name: String::new(),
                outcome: Outcome::Returned(100_000),
                reinvested: 0
            }]
        );
        assert_eq!(empires[0].bank, 100_000);
        assert!(bonds.is_empty());
        assert!(notices.is_empty());
        assert_eq!(
            buy_treasury(&mut empires[0], &g, 0, NOW),
            Err(RuleError::InvalidAmount { max: 107 })
        );
    }

    #[test]
    fn player_bonds_pay_the_issuer_then_the_holder() {
        let mut empires = two_empires();
        let mut g = galaxy();
        let (buyer, issuer) = pair_mut(&mut empires, 0, 1);
        assert_eq!(max_from(buyer, issuer), 50);
        let purchase = buy_from(buyer, issuer, 20, NOW).unwrap();
        assert!(!purchase.short);
        assert_eq!(buyer.money, 1_000_000 - 170_000);
        assert_eq!((issuer.money, issuer.bonds.outstanding), (170_000, 20));
        let mut bonds = vec![purchase.bond.unwrap()];
        assert_eq!(bonds[0].payout, 200_000);

        empires[0].turn += 10;
        let mut notices = Vec::new();
        let results = mature(
            &mut empires,
            0,
            &mut g,
            &mut bonds,
            &mut notices,
            NOW + 3_600,
        );
        assert_eq!(results[0].outcome, Outcome::Returned(200_000));
        assert_eq!(results[0].name, "Issuer Bonds");
        assert_eq!(empires[0].bank, 200_000);
        // 170,000 from money; no savings, so assets were sold for the rest.
        assert_eq!(empires[1].bonds.outstanding, 0);
        assert!(matches!(
            notices[0],
            Notice {
                recipient: 3,
                kind: NoticeKind::BondPayoff {
                    credits: 200_000,
                    assets_sold: true
                },
                ..
            }
        ));
    }

    #[test]
    fn a_ruined_issuer_crashes_its_bonds() {
        let mut empires = two_empires();
        let mut g = galaxy();
        let mut bonds = vec![Bond {
            holder: 0,
            issuer: Issuer::Empire(3),
            name: "Issuer Bonds".into(),
            count: 1,
            payout: 1_000_000_000,
            due_time: NOW,
            due_turn: -15,
        }];
        let mut notices = Vec::new();
        let results = mature(&mut empires, 0, &mut g, &mut bonds, &mut notices, NOW);
        let Outcome::Crashed(got) = results[0].outcome else {
            panic!("{results:?}");
        };
        assert!(got > 0 && got < 1_000_000_000);
        // Sold down to its last chunks.
        assert!(empires[1].soldiers <= 100 && empires[1].population <= 10);
        assert!(g.planets_market > 100);
    }

    #[test]
    fn a_full_bank_reinvests_the_rest() {
        let mut empires = two_empires();
        let mut g = galaxy();
        let mut bonds = vec![buy_treasury(&mut empires[0], &g, 1, NOW).unwrap()];
        empires[0].bank = LIMIT - 4_000;
        empires[0].money = LIMIT - 1_000;
        empires[0].turn = 100;
        let mut notices = Vec::new();
        let results = mature(
            &mut empires,
            0,
            &mut g,
            &mut bonds,
            &mut notices,
            NOW + 3_600,
        );
        // 4,000 into the bank, 1,000 into money; 5,000 wait.
        assert_eq!(results[0].outcome, Outcome::Returned(5_000));
        assert_eq!(results[0].reinvested, 5_000);
        assert_eq!((bonds[0].issuer, bonds[0].payout), (Issuer::Settled, 5_000));
        // Paid on a later turn, once there is room.
        empires[0].money = 0;
        let results = mature(
            &mut empires,
            0,
            &mut g,
            &mut bonds,
            &mut notices,
            NOW + 3_700,
        );
        assert_eq!(results[0].outcome, Outcome::Returned(5_000));
        assert!(bonds.is_empty());
    }

    #[test]
    fn bonds_of_a_gone_issuer_crash() {
        let mut empires = two_empires();
        let mut bonds = vec![Bond {
            holder: 0,
            issuer: Issuer::Empire(3),
            name: "Issuer Bonds".into(),
            count: 2,
            payout: 20_000,
            due_time: NOW,
            due_turn: -15,
        }];
        empires[1].bonds.outstanding = 2;
        forget_empire(3, &mut bonds, &mut empires);
        assert_eq!((bonds[0].issuer, bonds[0].payout), (Issuer::Gone, 0));
        let mut g = galaxy();
        let results = mature(&mut empires, 0, &mut g, &mut bonds, &mut Vec::new(), NOW);
        assert_eq!(results[0].outcome, Outcome::Lost);

        let mut bonds = vec![Bond {
            holder: 0,
            issuer: Issuer::Empire(3),
            ..bond_template()
        }];
        forget_empire(0, &mut bonds, &mut empires);
        assert!(bonds.is_empty());
        assert_eq!(empires[1].bonds.outstanding, 0);
    }

    fn bond_template() -> Bond {
        Bond {
            holder: 0,
            issuer: Issuer::Treasury,
            name: String::new(),
            count: 2,
            payout: 20_000,
            due_time: NOW,
            due_turn: 0,
        }
    }

    #[test]
    fn offers_are_checked() {
        let mut offer = first_offer("X".into());
        assert_eq!(check_offer(&offer), Ok(()));
        offer.turns = 0;
        offer.hours = 0;
        assert_eq!(check_offer(&offer), Err(OfferError::NoMaturity));
        offer.turns = 1;
        // (100,000 - 8,500) / 3 × 30 > 8,500
        offer.payout = 100_000;
        assert_eq!(check_offer(&offer), Err(OfferError::TooProfitable));
        offer.payout = 3_000_000;
        assert_eq!(check_offer(&offer), Err(OfferError::OutOfRange));
    }

    #[test]
    fn the_issuers_room_limits_a_purchase() {
        let mut empires = two_empires();
        empires[1].money = LIMIT - 8_500;
        empires[1].bank = LIMIT - 8_500;
        let (buyer, issuer) = pair_mut(&mut empires, 0, 1);
        let purchase = buy_from(buyer, issuer, 5, NOW).unwrap();
        assert!(purchase.short);
        assert_eq!(purchase.bond.unwrap().count, 2);
        assert_eq!((issuer.money, issuer.bank), (LIMIT, LIMIT));
    }

    #[test]
    fn sellers_exclude_the_buyer_and_the_sold_out() {
        let mut empires = two_empires();
        assert_eq!(sellers(&empires, 0).count(), 1);
        assert_eq!(sellers(&empires, 3).count(), 0);
        empires[1].bonds.outstanding = 50;
        assert_eq!(sellers(&empires, 0).count(), 0);
    }
}
