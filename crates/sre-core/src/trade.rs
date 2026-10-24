//! Trade deals between empires (`docs/game/diplomacy.md`, "Trading";
//! segment `6e3e`). A deal travels: the sender's offer leaves at once; the
//! receiver accepts, rejects or keeps it on its next turn; the record comes
//! back to the sender with the demanded goods, or with the offer.

use crate::empire::Empire;
use crate::error::RuleError;
use crate::money::{self, LIMIT};
use crate::pair_mut;
use crate::treaty::TreatyKind;

/// Days a deal waits for an answer (resource `Trade.Expire`, default 4).
pub const EXPIRE_DAYS: i16 = 4;

/// The goods of one side of a deal (`6e3e:0152`, `0x20` bytes).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Goods {
    pub soldiers: i32,
    pub fighters: i32,
    pub heavy_cruisers: i32,
    pub generals: i32,
    pub carriers: i32,
    pub credits: i32,
    pub food: i32,
    pub agents: i32,
}

/// The items of a deal, in the order of the trading screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Good {
    Soldiers,
    Fighters,
    Generals,
    Credits,
    Food,
    Agents,
    HeavyCruisers,
    Carriers,
}

impl Good {
    /// The screen's order: "Soldiers, Fighters, Generals, Money, Food,
    /// Agents, Cruisers, Carriers".
    pub const ALL: [Good; 8] = [
        Good::Soldiers,
        Good::Fighters,
        Good::Generals,
        Good::Credits,
        Good::Food,
        Good::Agents,
        Good::HeavyCruisers,
        Good::Carriers,
    ];
}

impl Goods {
    pub fn get(&self, good: Good) -> i32 {
        match good {
            Good::Soldiers => self.soldiers,
            Good::Fighters => self.fighters,
            Good::Generals => self.generals,
            Good::Credits => self.credits,
            Good::Food => self.food,
            Good::Agents => self.agents,
            Good::HeavyCruisers => self.heavy_cruisers,
            Good::Carriers => self.carriers,
        }
    }

    pub fn set(&mut self, good: Good, amount: i32) {
        *match good {
            Good::Soldiers => &mut self.soldiers,
            Good::Fighters => &mut self.fighters,
            Good::Generals => &mut self.generals,
            Good::Credits => &mut self.credits,
            Good::Food => &mut self.food,
            Good::Agents => &mut self.agents,
            Good::HeavyCruisers => &mut self.heavy_cruisers,
            Good::Carriers => &mut self.carriers,
        } = amount;
    }

    pub fn is_empty(&self) -> bool {
        Good::ALL.iter().all(|&g| self.get(g) == 0)
    }

    /// The value counted in net worth while the goods travel (`6e3e:01c5`).
    pub fn value(&self) -> i32 {
        self.credits / 100_000
            + 7 * self.agents
            + self.soldiers
            + self.fighters
            + 3 * self.heavy_cruisers
            + 3 * self.carriers
            + 2 * self.generals
    }

    /// Carriers needed to move these goods (`6e3e:03da`): heavy cruisers
    /// and credits need none, and carriers in the block carry themselves.
    pub fn carriers_needed(&self) -> i32 {
        let ceil = |n: i32, per: i32| (n.max(0) + per - 1) / per;
        (ceil(self.fighters + self.generals + 3 * self.agents, 150)
            + ceil(self.soldiers, 500)
            + ceil(self.food, 10_000)
            - self.carriers)
            .max(0)
    }
}

/// What an empire owns of a good.
pub fn owned(empire: &Empire, good: Good) -> i32 {
    match good {
        Good::Soldiers => empire.soldiers,
        Good::Fighters => empire.fighters,
        Good::Generals => empire.generals,
        Good::Credits => empire.money,
        Good::Food => empire.food,
        Good::Agents => empire.agents,
        Good::HeavyCruisers => empire.heavy_cruisers,
        Good::Carriers => empire.carriers,
    }
}

/// Adds goods to an empire (negative to take them): credits through the
/// money class, the part above 2,000,000,000 into the bank.
fn add(empire: &mut Empire, goods: &Goods, sign: i32) {
    empire.soldiers += sign * goods.soldiers;
    empire.fighters += sign * goods.fighters;
    empire.heavy_cruisers += sign * goods.heavy_cruisers;
    empire.generals += sign * goods.generals;
    empire.carriers += sign * goods.carriers;
    empire.food += sign * goods.food;
    empire.agents += sign * goods.agents;
    let credits = sign * goods.credits;
    if credits > 0 {
        let to_money = credits.min((LIMIT - empire.money).max(0));
        empire.money += to_money;
        empire.bank = money::credit(empire.bank, credits - to_money);
    } else {
        empire.money = money::debit(empire.money, -credits);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Waiting for the receiver's answer.
    Pending,
    /// Accepted: the demanded goods travel back to the sender.
    Accepted,
    /// Rejected or refused: the offer travels back.
    Rejected,
    /// The fleet could not continue (an empire gone, or the deal expired):
    /// the offer travels back.
    Returned,
}

/// A deal (`6e3e:04b0`, the `Trading.II` record).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deal {
    pub sender: usize,
    pub receiver: usize,
    pub status: Status,
    pub offer: Goods,
    pub demand: Goods,
    /// Days left for an answer.
    pub days_left: i16,
}

/// The carriers a deal needs (`6e3e:05fe`): the larger of both sides.
pub fn fleet_needed(offer: &Goods, demand: &Goods) -> i32 {
    offer.carriers_needed().max(demand.carriers_needed())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    /// More of a good offered than owned.
    NotOwned(Good),
    /// "You don't have enough carriers to send the fleet." (`needed`, and
    /// how many more than owned.)
    NotEnoughCarriers { needed: i32, missing: i32 },
    /// Nothing offered and nothing demanded.
    Empty,
}

/// Sends a deal (`6e3e:108f`): the offer leaves the sender at once, and
/// its value counts as goods in transit.
pub fn send(
    sender: &mut Empire,
    receiver: usize,
    offer: Goods,
    demand: Goods,
) -> Result<Deal, SendError> {
    if offer.is_empty() && demand.is_empty() {
        return Err(SendError::Empty);
    }
    for good in Good::ALL {
        let amount = offer.get(good);
        if amount < 0 || amount > owned(sender, good) || demand.get(good) < 0 {
            return Err(SendError::NotOwned(good));
        }
    }
    let needed = fleet_needed(&offer, &demand);
    let available = sender.carriers - offer.carriers;
    if needed > available {
        return Err(SendError::NotEnoughCarriers {
            needed,
            missing: needed - available,
        });
    }
    add(sender, &offer, -1);
    sender.goods_in_transit += offer.value();
    Ok(Deal {
        sender: sender.number,
        receiver,
        status: Status::Pending,
        offer,
        demand,
        days_left: EXPIRE_DAYS,
    })
}

/// Why the receiver cannot simply accept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Obstacle {
    /// "However, since you are in protection, you cannot trade with other
    /// empires.": refused at once.
    Protection,
    /// "However, you no longer have any relations with that empire.":
    /// refused at once.
    NoRelations,
    /// "However, you can not meet the demands right now.": keep for later
    /// or reject.
    CannotPay,
}

/// What stops the receiver from accepting (`6e3e:13c4`, `6e3e:1290`).
pub fn obstacle(receiver: &Empire, deal: &Deal) -> Option<Obstacle> {
    if receiver.turn < 0 {
        return Some(Obstacle::Protection);
    }
    if receiver.treaties[deal.sender].kind == TreatyKind::NoRelations {
        return Some(Obstacle::NoRelations);
    }
    let cannot_pay = Good::ALL
        .iter()
        .any(|&g| deal.demand.get(g) - deal.offer.get(g) > owned(receiver, g));
    cannot_pay.then_some(Obstacle::CannotPay)
}

/// The receiver accepts: it gains the offer and pays the demand; the
/// demanded goods travel back to the sender.
///
/// Observed (issue #7): the sender's goods in transit fell by the offer's
/// value at the acceptance, not on its next turn.
// RE-CHECK(flow): the remake counts the demand's value as the sender's goods
// in transit until they arrive; not tested with a demand of goods [orig
// 6e3e:13c4]
pub fn accept(
    empires: &mut [Empire],
    receiver: usize,
    sender: usize,
    deal: &mut Deal,
) -> Result<(), RuleError> {
    let (to, from) = pair_mut(empires, receiver, sender);
    if obstacle(to, deal).is_some() {
        return Err(RuleError::InvalidAmount { max: 0 });
    }
    add(to, &deal.offer, 1);
    add(to, &deal.demand, -1);
    from.goods_in_transit += deal.demand.value() - deal.offer.value();
    deal.status = Status::Accepted;
    Ok(())
}

/// The receiver rejects (or is refused): the offer travels back.
pub fn reject(deal: &mut Deal) {
    deal.status = Status::Rejected;
}

/// What came back to the sender (`6e3e:1b9a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// "X accepted your trade agreement."
    Accepted { from: usize },
    /// "X rejected your trade agreement."
    Rejected { from: usize },
    /// "A trading fleet was not able to continue, and has returned."
    Returned,
}

/// The deals back at the sender `me` (turn step 4): the goods are added
/// and the deals closed.
pub fn arrivals(me: &mut Empire, deals: &mut Vec<Deal>) -> Vec<Back> {
    let mut back = Vec::new();
    deals.retain(|deal| {
        if deal.sender != me.number || deal.status == Status::Pending {
            return true;
        }
        let (goods, news) = match deal.status {
            Status::Accepted => (
                deal.demand,
                Back::Accepted {
                    from: deal.receiver,
                },
            ),
            Status::Rejected => (
                deal.offer,
                Back::Rejected {
                    from: deal.receiver,
                },
            ),
            _ => (deal.offer, Back::Returned),
        };
        add(me, &goods, 1);
        me.goods_in_transit = (me.goods_in_transit - goods.value()).max(0);
        back.push(news);
        false
    });
    back
}

/// The deals waiting for `me`'s answer.
pub fn incoming(deals: &[Deal], me: usize) -> Vec<usize> {
    deals
        .iter()
        .enumerate()
        .filter(|(_, d)| d.receiver == me && d.status == Status::Pending)
        .map(|(i, _)| i)
        .collect()
}

/// The daily maintenance: an unanswered deal expires and travels back.
pub fn expire(deals: &mut [Deal]) {
    for deal in deals.iter_mut().filter(|d| d.status == Status::Pending) {
        deal.days_left -= 1;
        if deal.days_left <= 0 {
            deal.status = Status::Returned;
        }
    }
}

/// An empire leaves the galaxy (`6e3e:0088`): its own deals are lost, and
/// the deals sent to it travel back.
pub fn forget_empire(slot: usize, deals: &mut Vec<Deal>) {
    deals.retain(|d| d.sender != slot);
    for deal in deals.iter_mut().filter(|d| d.receiver == slot) {
        // An accepted deal already paid: its demanded goods still arrive.
        if deal.status != Status::Accepted {
            deal.status = Status::Returned;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;
    use crate::treaty::Treaty;

    fn two() -> Vec<Empire> {
        let mut a = samples::turn5();
        a.turn = 2;
        let mut b = samples::turn5();
        b.number = 1;
        b.turn = 2;
        let trade = Treaty {
            days_left: 5,
            kind: TreatyKind::FreeTrade,
            ..Treaty::default()
        };
        a.treaties[1] = trade;
        b.treaties[0] = trade;
        vec![a, b]
    }

    /// Issue #7: 2000 food and 400 soldiers for 20,000 credits.
    fn issue7() -> (Goods, Goods) {
        (
            Goods {
                soldiers: 400,
                food: 2_000,
                ..Goods::default()
            },
            Goods {
                credits: 20_000,
                ..Goods::default()
            },
        )
    }

    #[test]
    fn the_deal_of_issue_7() {
        let mut e = two();
        e[1].soldiers = 698;
        e[1].food = 2_000;
        e[0].money = 50_000;
        let (offer, demand) = issue7();
        // ceil(400 / 500) + ceil(2000 / 10000)
        assert_eq!(fleet_needed(&offer, &demand), 2);
        let mut deal = send(&mut e[1], 0, offer, demand).unwrap();
        assert_eq!((e[1].soldiers, e[1].food), (298, 0));
        assert_eq!(e[1].goods_in_transit, 400);
        assert_eq!(incoming(&[deal.clone()], 0), [0]);

        assert_eq!(obstacle(&e[0], &deal), None);
        accept(&mut e, 0, 1, &mut deal).unwrap();
        assert_eq!((e[0].soldiers, e[0].food, e[0].money), (518, 2_000, 30_000));
        // The sender's value falls at the acceptance; the receiver's stays.
        assert_eq!((e[1].goods_in_transit, e[0].goods_in_transit), (0, 0));

        let mut deals = vec![deal];
        let money = e[1].money;
        assert_eq!(
            arrivals(&mut e[1], &mut deals),
            [Back::Accepted { from: 0 }]
        );
        assert_eq!(e[1].money, money + 20_000);
        assert!(deals.is_empty());
    }

    #[test]
    fn a_rejected_deal_brings_the_offer_back() {
        let mut e = two();
        let offer = Goods {
            fighters: 50,
            ..Goods::default()
        };
        let mut deal = send(&mut e[0], 1, offer, Goods::default()).unwrap();
        assert_eq!((e[0].fighters, e[0].goods_in_transit), (39, 50));
        reject(&mut deal);
        let mut deals = vec![deal];
        assert_eq!(
            arrivals(&mut e[0], &mut deals),
            [Back::Rejected { from: 1 }]
        );
        assert_eq!((e[0].fighters, e[0].goods_in_transit), (89, 0));
    }

    #[test]
    fn refusals_and_payment() {
        let mut e = two();
        let (offer, demand) = issue7();
        let deal = Deal {
            sender: 1,
            receiver: 0,
            status: Status::Pending,
            offer,
            demand,
            days_left: 4,
        };
        e[0].money = 19_999;
        assert_eq!(obstacle(&e[0], &deal), Some(Obstacle::CannotPay));
        e[0].money = 20_000;
        assert_eq!(obstacle(&e[0], &deal), None);
        e[0].treaties[1] = Treaty::default();
        assert_eq!(obstacle(&e[0], &deal), Some(Obstacle::NoRelations));
        e[0].turn = -3;
        assert_eq!(obstacle(&e[0], &deal), Some(Obstacle::Protection));
    }

    #[test]
    fn carriers_limit_the_fleet() {
        let mut e = two();
        e[0].soldiers = 5_000;
        e[0].carriers = 4;
        let offer = Goods {
            soldiers: 5_000,
            ..Goods::default()
        };
        assert_eq!(
            send(&mut e[0], 1, offer, Goods::default()),
            Err(SendError::NotEnoughCarriers {
                needed: 10,
                missing: 6
            })
        );
        // Carriers sent carry themselves, but no longer count as available.
        let offer = Goods {
            soldiers: 1_000,
            carriers: 2,
            ..Goods::default()
        };
        assert_eq!(offer.carriers_needed(), 0);
        assert!(send(&mut e[0], 1, offer, Goods::default()).is_ok());
        assert_eq!(
            send(&mut e[0], 1, Goods::default(), Goods::default()),
            Err(SendError::Empty)
        );
        let too_much = Goods {
            agents: 1,
            ..Goods::default()
        };
        assert_eq!(
            send(&mut e[0], 1, too_much, Goods::default()),
            Err(SendError::NotOwned(Good::Agents))
        );
    }

    #[test]
    fn unanswered_deals_expire_and_gone_empires_return_them() {
        let mut e = two();
        let offer = Goods {
            fighters: 10,
            ..Goods::default()
        };
        let mut deals = vec![send(&mut e[0], 1, offer, Goods::default()).unwrap()];
        for _ in 0..3 {
            expire(&mut deals);
        }
        assert_eq!(deals[0].status, Status::Pending);
        expire(&mut deals);
        assert_eq!(deals[0].status, Status::Returned);
        assert_eq!(arrivals(&mut e[0], &mut deals), [Back::Returned]);
        assert_eq!(e[0].fighters, 89);

        let mut deals = vec![send(&mut e[0], 1, offer, Goods::default()).unwrap()];
        forget_empire(1, &mut deals);
        assert_eq!(deals[0].status, Status::Returned);
        forget_empire(0, &mut deals);
        assert!(deals.is_empty());
    }

    #[test]
    fn credits_above_the_cap_go_to_the_bank() {
        let mut e = two();
        e[0].money = LIMIT - 100;
        add(
            &mut e[0],
            &Goods {
                credits: 1_000,
                ..Goods::default()
            },
            1,
        );
        assert_eq!((e[0].money, e[0].bank), (LIMIT, 900));
    }
}
