//! The Solar Bank (turn step 15, also from the food market and the bill;
//! `docs/game/bank.md`) and its investments: bonds.

use sre_core::bank::{self, LoanOffer};
use sre_core::bonds::{self, Bond, Matured, OfferError, Outcome};
use sre_core::empire::Empire;
use sre_core::money::LIMIT;
use sre_core::notice::{Notice, NoticeKind};
use sre_ui::format::{color, group_thousands};
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::error::Result;
use crate::session::Session;

/// The name shown for a bond: its issuer's, or the Treasury's.
fn bond_name(name: &str) -> String {
    if name.is_empty() {
        t!("bonds-treasury")
    } else {
        name.to_string()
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

fn menu_entry(key: char, label: &str) -> String {
    format!(
        "{}[{key}] {}{label}{}",
        color::MENU_KEY,
        color::MENU_ITEM,
        color::NORMAL
    )
}

impl<T: Term> Session<'_, T> {
    /// The bank's menu (`3e40:0000`): "Withdraw, take a Loan, Invest, Bonds,
    /// Deposit, or Quit", and the hidden "See Investments" (`S`).
    // RE-CHECK(flow): Invest and Bonds depend on the resource
    // Bank.Investments in the original; the remake always offers them
    // (docs/DESIGN.md, "Registration") [orig 3e40:0000]
    pub(crate) fn bank(&mut self) -> Result<()> {
        self.console.newline();
        self.console
            .line(&t!("bank-welcome", bank = name(&t!("bank-name"))));
        loop {
            let empire = self.empire().clone();
            self.console.newline();
            self.console.line(&if empire.bank < 0 {
                let loan = -i64::from(empire.bank);
                t!("bank-loan", money = empire.money, loan = loan)
            } else {
                t!("bank-savings", money = empire.money, bank = empire.bank)
            });
            let (menu, keys) = if empire.bank > 0 {
                (t!("bank-menu-savings"), "WIBDSQ")
            } else {
                (t!("bank-menu-loan"), "LIBDSQ")
            };
            match self.console.ask_choice(&menu, keys, b'Q')? {
                b'D' => self.deposit()?,
                b'W' => self.withdraw()?,
                b'L' => self.borrow()?,
                b'I' => self.make_investment()?,
                b'B' => self.investments()?,
                b'S' => self.list_investments(),
                _ => return Ok(()),
            }
        }
    }

    fn deposit(&mut self) -> Result<()> {
        let rate = self.galaxy.interest_rate;
        let empire = self.empire().clone();
        let max = bank::deposit_max(&empire);
        let prompt = if empire.bank >= 0 {
            t!("bank-deposit", rate = rate, max = max)
        } else {
            let loan = -i64::from(empire.bank);
            self.console
                .line(&t!("bank-repay-loan", loan = loan, rate = rate));
            t!("bank-repay", max = max)
        };
        let amount = self.console.ask_amount(&prompt, 0, max.into())? as i32;
        if amount > 0 && bank::deposit(self.empire(), amount).is_ok() {
            self.save()?;
        }
        Ok(())
    }

    fn withdraw(&mut self) -> Result<()> {
        let (max, capped) = bank::withdraw_max(self.empire());
        if capped {
            self.console
                .line(&t!("bank-withdraw-capped", limit = LIMIT));
        }
        let prompt = t!("bank-withdraw", max = max);
        let amount = self.console.ask_amount(&prompt, 0, max.into())? as i32;
        if amount > 0 && bank::withdraw(self.empire(), amount).is_ok() {
            self.save()?;
        }
        Ok(())
    }

    fn borrow(&mut self) -> Result<()> {
        let rate = self.galaxy.interest_rate;
        let max = match bank::loan_offer(self.empire()) {
            LoanOffer::NotOffered => return Ok(()),
            LoanOffer::Overdrawn => {
                self.console.line(&t!("bank-overdrawn"));
                return Ok(());
            }
            LoanOffer::Available {
                max,
                environmentalist,
            } => {
                if environmentalist {
                    self.console.line(&t!("bank-environmentalist"));
                }
                max
            }
        };
        let prompt = t!("bank-borrow", rate = rate, max = max);
        let amount = self.console.ask_amount(&prompt, 0, max.into())? as i32;
        if amount <= 0 {
            return Ok(());
        }
        let terms = bank::loan_terms(amount, rate);
        self.console
            .line(&t!("bank-finance-charge", credits = terms.finance_charge));
        self.console
            .line(&t!("bank-yearly-payment", credits = terms.yearly_payment));
        if !self.console.ask_yes_no(&t!("bank-loan-sure"), false)? {
            return Ok(());
        }
        let index = self.index();
        if let Ok(loan) = bank::take_loan(&mut self.empires[index], &self.galaxy, amount) {
            if loan.short {
                self.console.line(&t!("bank-loan-short"));
            }
            self.save()?;
        }
        Ok(())
    }

    /// The investments menu (`1719:10b8`).
    // RE-CHECK(flow): the remake reaches it with the bank's [B]onds key and
    // the purchase with [I]nvest [orig 3e40:0000]
    fn investments(&mut self) -> Result<()> {
        loop {
            self.console.newline();
            self.console.title(&t!("investments-title"));
            for (key, label) in [
                ('L', t!("investments-list")),
                ('M', t!("investments-make")),
                ('C', t!("investments-configure")),
                ('K', t!("investments-cancel")),
                ('Q', t!("investments-quit")),
            ] {
                self.console.line(&menu_entry(key, &label));
            }
            match self
                .console
                .ask_choice(&t!("investments-which"), "LMCKQ", b'Q')?
            {
                b'L' => self.list_investments(),
                b'M' => self.make_investment()?,
                b'C' => self.configure_bonds()?,
                b'K' => self.cancel_bonds()?,
                _ => return Ok(()),
            }
        }
    }

    /// The bonds the player holds (`4c47:29cb`).
    fn list_investments(&mut self) {
        let slot = self.empire().number;
        let held: Vec<Bond> = self
            .bonds
            .iter()
            .filter(|b| b.holder == slot)
            .cloned()
            .collect();
        self.console.newline();
        if held.is_empty() {
            self.console.line(&t!("investments-none"));
            return;
        }
        self.console.line(&t!("investments-header"));
        for (i, bond) in held.iter().enumerate() {
            let label = bond_name(&bond.name);
            let padding = 32usize.saturating_sub(label.chars().count());
            self.console.line(&format!(
                "{}  {label}{}{}{}{}",
                cell(i as i64 + 1, 3),
                " ".repeat(padding),
                cell(bond.payout.into(), 14),
                cell(bond.due_turn.into(), 7),
                cell(bond.hours_left(self.now), 7),
            ));
        }
    }

    /// "Make an Investment" (`1719:0394`): Galactic Treasury Bonds, or the
    /// bonds another empire offers.
    fn make_investment(&mut self) -> Result<()> {
        let slot = self.empire().number;
        let sellers: Vec<Empire> = bonds::sellers(&self.empires, slot).cloned().collect();
        self.console.newline();
        self.console.title(&t!("invest-title"));
        self.console.line(&menu_entry('1', &t!("bonds-treasury")));
        for (i, seller) in sellers.iter().enumerate().take(8) {
            let label = t!(
                "invest-entry",
                bonds = seller.bonds.name.clone(),
                empire = name(&seller.name)
            );
            self.console
                .line(&menu_entry(char::from(b'2' + i as u8), &label));
        }
        let keys: String = (0..=sellers.len().min(8))
            .map(|i| char::from(b'1' + i as u8))
            .chain(['Q'])
            .collect();
        let choice = self
            .console
            .ask_choice(&t!("investments-which"), &keys, b'Q')?;
        match choice {
            b'1' => self.buy_treasury_bonds(),
            b'Q' => Ok(()),
            key => self.buy_bonds_from(sellers[usize::from(key - b'2')].number),
        }
    }

    fn buy_treasury_bonds(&mut self) -> Result<()> {
        let turns = bonds::treasury_turns(&self.galaxy);
        self.console.line(&t!("treasury-offer", turns = turns));
        let max = bonds::treasury_max(self.empire());
        let count =
            self.console
                .ask_amount(&t!("invest-how-many", max = max), 0, max.into())? as i32;
        if count <= 0 {
            return Ok(());
        }
        let index = self.index();
        if let Ok(bond) =
            bonds::buy_treasury(&mut self.empires[index], &self.galaxy, count, self.now)
        {
            self.console
                .line(&t!("invest-notified", year = bond.due_turn));
            self.bonds.push(bond);
            self.save()?;
        }
        Ok(())
    }

    fn buy_bonds_from(&mut self, issuer_slot: usize) -> Result<()> {
        let index = self.index();
        let Some(issuer) = self.empires.iter().position(|e| e.number == issuer_slot) else {
            return Ok(());
        };
        let offer = self.empires[issuer].bonds.clone();
        self.console.line(&t!(
            "player-offer",
            price = offer.price,
            payout = offer.payout,
            turns = offer.turns,
            hours = offer.hours
        ));
        let max = bonds::max_from(&self.empires[index], &self.empires[issuer]);
        let count =
            self.console
                .ask_amount(&t!("invest-how-many", max = max), 0, max.into())? as i32;
        if count <= 0 {
            return Ok(());
        }
        let (buyer, seller) = if index < issuer {
            let (left, right) = self.empires.split_at_mut(issuer);
            (&mut left[index], &mut right[0])
        } else {
            let (left, right) = self.empires.split_at_mut(index);
            (&mut right[0], &mut left[issuer])
        };
        if let Ok(purchase) = bonds::buy_from(buyer, seller, count, self.now) {
            if purchase.short {
                let got = purchase.bond.as_ref().map_or(0, |b| b.count);
                self.console.line(&t!("invest-short", count = got));
            }
            if let Some(bond) = purchase.bond {
                self.console
                    .line(&t!("invest-notified", year = bond.due_turn));
                self.bonds.push(bond);
            }
            // The issuer was paid.
            self.save_all()?;
        }
        Ok(())
    }

    /// "Configure your bonds" (`1719:0b7d`).
    fn configure_bonds(&mut self) -> Result<()> {
        let empire = self.empire().clone();
        self.console.newline();
        let mut offer = if empire.bonds.price <= 0 {
            self.console.line(&t!("bonds-not-offering"));
            if !self.console.ask_yes_no(&t!("bonds-offer-ask"), false)? {
                return Ok(());
            }
            let mut first =
                bonds::first_offer(t!("bonds-default-name", empire = empire.name.clone()));
            first.outstanding = empire.bonds.outstanding;
            first
        } else {
            let offer = &empire.bonds;
            self.console.line(&t!(
                "bonds-offering",
                bonds = name(&offer.name),
                price = offer.price,
                payout = offer.payout
            ));
            self.console.line(&t!(
                "bonds-maturity",
                turns = offer.turns,
                hours = offer.hours
            ));
            offer.clone()
        };
        if self
            .console
            .ask_yes_no(&t!("bonds-change-name"), offer.name.is_empty())?
        {
            self.console.line(&t!("bonds-name-prompt"));
            let typed = self.console.ask_text(">", 31)?;
            if !typed.trim().is_empty() {
                offer.name = typed.trim().to_string();
            }
        }
        offer.price = self.console.ask_number(
            &t!("bonds-price"),
            1,
            bonds::MAX_PRICE.into(),
            offer.price.max(1).into(),
        )? as i32;
        offer.payout = self.console.ask_number(
            &t!("bonds-payout"),
            0,
            bonds::MAX_PAYOUT.into(),
            offer.payout.into(),
        )? as i32;
        self.console.line(&t!("bonds-maturity-help"));
        offer.turns = self.console.ask_number(
            &t!("bonds-turns"),
            0,
            bonds::MAX_TURNS.into(),
            offer.turns.into(),
        )? as i16;
        offer.hours = self.console.ask_number(
            &t!("bonds-hours"),
            0,
            bonds::MAX_HOURS.into(),
            offer.hours.into(),
        )? as i16;
        offer.max_outstanding = self.console.ask_number(
            &t!("bonds-max"),
            1,
            bonds::MAX_OUTSTANDING.into(),
            offer.max_outstanding.max(1).into(),
        )? as i16;
        match bonds::check_offer(&offer) {
            Ok(()) => {
                self.empire().bonds = offer;
                self.save()?;
            }
            Err(OfferError::NoMaturity) => self.console.line(&t!("bonds-no-maturity")),
            Err(OfferError::TooProfitable) => self.console.line(&t!("bonds-too-profitable")),
            // The prompts keep every value in range.
            Err(OfferError::OutOfRange) => {}
        }
        Ok(())
    }

    /// "Kancel bond offers": no more sales; the bonds sold stay due.
    fn cancel_bonds(&mut self) -> Result<()> {
        if self.empire().bonds.price <= 0 {
            self.console.line(&t!("bonds-not-offering"));
            return Ok(());
        }
        if self.console.ask_yes_no(&t!("bonds-stop"), false)? {
            self.empire().bonds.price = 0;
            self.save()?;
        }
        Ok(())
    }

    /// The bonds matured at turn step 5 (`4c47:2c42`).
    pub(crate) fn show_matured(&mut self, matured: &[Matured]) {
        for bond in matured {
            let bonds = name(&bond_name(&bond.name));
            self.console.line(&match bond.outcome {
                Outcome::Returned(credits) => {
                    t!("bonds-returned", bonds = bonds, credits = credits)
                }
                Outcome::Crashed(credits) => {
                    t!("bonds-crashed-some", bonds = bonds, credits = credits)
                }
                Outcome::Lost => t!("bonds-crashed", bonds = bonds),
            });
            if bond.reinvested > 0 {
                self.console
                    .line(&t!("bonds-reinvested", credits = bond.reinvested));
            }
        }
    }

    /// What happened to the empire since its last turn.
    pub(crate) fn show_notices(&mut self, notices: &[Notice]) {
        for notice in notices {
            match notice.kind {
                NoticeKind::BondPayoff {
                    credits,
                    assets_sold,
                } => {
                    self.console
                        .line(&t!("notice-bond-payoff", credits = credits));
                    if assets_sold {
                        self.console.line(&t!("notice-assets-sold"));
                    }
                }
                ref other => self.show_attack_notice(other),
            }
        }
    }
}
