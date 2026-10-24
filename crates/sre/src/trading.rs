//! Trade deals (`docs/game/diplomacy.md`, "Trading"): sent at turn step
//! 18, answered and returned at turn step 4.

use sre_core::trade::{self, Back, Good, Goods, Obstacle, SendError};
use sre_ui::format::{color, group_thousands, number};
use sre_ui::{Term, t};

use crate::error::Result;
use crate::session::Session;

/// The good's name in a sentence ("400 soldiers").
fn good_name(good: Good, count: i64) -> String {
    match good {
        Good::Soldiers => t!("unit-soldier", count = count),
        Good::Fighters => t!("unit-fighter", count = count),
        Good::Generals => t!("unit-general", count = count),
        Good::Credits => t!("unit-credit", count = count),
        Good::Food => t!("unit-food", count = count),
        Good::Agents => t!("unit-agent", count = count),
        Good::HeavyCruisers => t!("unit-heavy-cruiser", count = count),
        Good::Carriers => t!("unit-carrier", count = count),
    }
}

/// The good's name in the trading table ("Soldiers", "Money").
fn table_name(good: Good) -> String {
    match good {
        Good::Soldiers => t!("trade-item-soldiers"),
        Good::Fighters => t!("trade-item-fighters"),
        Good::Generals => t!("trade-item-generals"),
        Good::Credits => t!("trade-item-money"),
        Good::Food => t!("trade-item-food"),
        Good::Agents => t!("trade-item-agents"),
        Good::HeavyCruisers => t!("trade-item-cruisers"),
        Good::Carriers => t!("trade-item-carriers"),
    }
}

/// "400 soldiers and 2000 megatons of food", or "nothing".
fn goods_list(goods: &Goods) -> String {
    let items: Vec<String> = Good::ALL
        .iter()
        .filter(|&&g| goods.get(g) > 0)
        .map(|&g| {
            format!(
                "{} {}",
                number(goods.get(g).into()),
                good_name(g, goods.get(g).into())
            )
        })
        .collect();
    if items.is_empty() {
        t!("trade-nothing")
    } else {
        crate::screens::join(&items)
    }
}

/// A number right-aligned in `width` columns, highlighted.
fn cell(value: i64, width: usize) -> String {
    let text = group_thousands(value);
    format!(
        "{}{}{}{}",
        " ".repeat(width.saturating_sub(text.len())),
        color::NUMBER,
        text,
        color::NORMAL
    )
}

impl<T: Term> Session<'_, T> {
    /// Turn step 4: the deals back from their receivers, then the deals to
    /// answer (`6e3e:1f14`, `6e3e:13c4`).
    pub(crate) fn trade_news(&mut self) -> Result<()> {
        let me = self.index();
        for back in trade::arrivals(&mut self.empires[me], &mut self.deals) {
            let line = match back {
                Back::Accepted { from } => t!("trade-accepted-by", empire = self.empire_name(from)),
                Back::Rejected { from } => t!("trade-rejected-by", empire = self.empire_name(from)),
                Back::Returned => t!("trade-returned"),
            };
            self.console.line(&line);
        }
        let slot = self.empires[me].number;
        for deal_index in trade::incoming(&self.deals, slot) {
            let deal = self.deals[deal_index].clone();
            self.console.newline();
            self.console.line(&t!(
                "trade-received",
                empire = self.empire_name(deal.sender)
            ));
            self.console.line(&t!(
                "trade-terms",
                offer = goods_list(&deal.offer),
                demand = goods_list(&deal.demand)
            ));
            match trade::obstacle(&self.empires[me], &deal) {
                Some(Obstacle::Protection) => {
                    self.console.line(&t!("trade-in-protection"));
                    trade::reject(&mut self.deals[deal_index]);
                }
                Some(Obstacle::NoRelations) => {
                    self.console.line(&t!("trade-no-relations"));
                    trade::reject(&mut self.deals[deal_index]);
                }
                Some(Obstacle::CannotPay) => {
                    self.console.line(&t!("trade-cannot-pay"));
                    if self
                        .console
                        .ask_choice(&t!("trade-keep-or-reject"), "KR", b'K')?
                        == b'R'
                    {
                        trade::reject(&mut self.deals[deal_index]);
                    }
                }
                None => match self.console.ask_choice(&t!("trade-accept"), "YNI", b'I')? {
                    b'Y' => {
                        let sender = self
                            .empires
                            .iter()
                            .position(|e| e.number == deal.sender)
                            .expect("the sender is in the galaxy");
                        let mut answered = deal.clone();
                        if trade::accept(&mut self.empires, me, sender, &mut answered).is_ok() {
                            self.deals[deal_index] = answered;
                        }
                    }
                    b'N' => trade::reject(&mut self.deals[deal_index]),
                    _ => {}
                },
            }
        }
        Ok(())
    }

    /// Turn step 18 (`6e3e:2429`): trade deals, when out of protection.
    // RE-CHECK(flow): the screens of a deal (choosing the empire, the offer
    // and demand tables, the keys) are the remake's; the texts are the
    // original's [orig 6e3e:087f]
    pub(crate) fn trading(&mut self) -> Result<()> {
        if self.empire().turn < 0 {
            return Ok(());
        }
        while self.console.ask_yes_no(&t!("trade-ask"), false)? {
            let Some(partner) = self.choose_empire(&t!("trade-to-whom"))? else {
                continue;
            };
            let offer = self.edit_goods(Goods::default(), None, true)?;
            let demand = self.edit_goods(Goods::default(), Some(&offer), false)?;
            let index = self.index();
            let needed = trade::fleet_needed(&offer, &demand);
            if needed > self.empires[index].carriers - offer.carriers {
                self.console.line(&t!("trade-not-enough-carriers"));
                continue;
            }
            if !self.console.ask_yes_no(&t!("trade-send"), true)? {
                continue;
            }
            match trade::send(&mut self.empires[index], partner, offer, demand) {
                Ok(deal) => {
                    self.deals.push(deal);
                    self.console.line(&t!("trade-sent"));
                    self.save()?;
                }
                Err(SendError::NotEnoughCarriers { .. }) => {
                    self.console.line(&t!("trade-not-enough-carriers"));
                }
                Err(_) => self.console.line(&t!("market-refused")),
            }
        }
        Ok(())
    }

    /// "Your Offer" / "Your Demands": goods chosen item by item; Enter when
    /// done. `offer` is set when editing the demand (for the fleet).
    fn edit_goods(
        &mut self,
        mut goods: Goods,
        offer: Option<&Goods>,
        sending: bool,
    ) -> Result<Goods> {
        loop {
            let empire = self.empire().clone();
            self.console.newline();
            self.console.title(&if sending {
                t!("trade-your-offer")
            } else {
                t!("trade-your-demands")
            });
            self.console.line(&if sending {
                t!("trade-offer-header")
            } else {
                t!("trade-demand-header")
            });
            for (i, good) in Good::ALL.into_iter().enumerate() {
                let label = table_name(good);
                let padding = 16usize.saturating_sub(label.chars().count());
                let mut row = format!(
                    "{}[{}] {}{label}{}{}{}",
                    color::MENU_KEY,
                    i + 1,
                    color::MENU_ITEM,
                    color::NORMAL,
                    " ".repeat(padding),
                    cell(goods.get(good).into(), 14),
                );
                if sending {
                    row += &cell(trade::owned(&empire, good).into(), 14);
                }
                self.console.line(&row);
            }
            let (sent, demanded) = match offer {
                Some(offer) => (*offer, goods),
                None => (goods, Goods::default()),
            };
            let needed = trade::fleet_needed(&sent, &demanded);
            if needed > 0 {
                self.console
                    .line(&t!("trade-fleet-requires", carriers = needed));
                let missing = needed - (empire.carriers - sent.carriers);
                if missing > 0 {
                    self.console
                        .line(&t!("trade-more-carriers", carriers = missing));
                }
            }
            let key = self
                .console
                .ask_choice(&t!("trade-which-item"), "12345678\n", b'\n')?;
            if key == b'\n' {
                return Ok(goods);
            }
            let good = Good::ALL[usize::from(key - b'1')];
            let max = if sending {
                trade::owned(&empire, good).max(0)
            } else {
                sre_core::money::LIMIT
            };
            let prompt = if sending {
                t!("trade-new-send", item = good_name(good, 2), max = max)
            } else {
                t!("trade-new-demand", item = good_name(good, 2), max = max)
            };
            let amount = self
                .console
                .ask_amount(&prompt, goods.get(good).into(), max.into())?;
            goods.set(good, amount as i32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goods_read_as_a_list() {
        let goods = Goods {
            soldiers: 400,
            food: 2_000,
            ..Goods::default()
        };
        let plain = sre_ui::terminal::ScriptedTerm::strip_colors(&goods_list(&goods));
        assert_eq!(plain, "400 soldiers and 2000 megatons of food");
        let one = Goods {
            credits: 20_000,
            ..Goods::default()
        };
        let plain = sre_ui::terminal::ScriptedTerm::strip_colors(&goods_list(&one));
        assert_eq!(plain, "20,000 credits");
    }
}
