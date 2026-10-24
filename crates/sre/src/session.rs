//! A play session in one galaxy, inside its lock (`docs/game/turn.md`).
//!
//! The game is saved after every turn step and every trade, each save in
//! one transaction, so a turn broken off (Ctrl+C, a lost connection)
//! resumes at the next session where it stopped, as in the original.

use sre_core::bonds::{self, Bond};
use sre_core::civil_war;
use sre_core::covert::Mission;
use sre_core::empire::{Empire, TurnStep};
use sre_core::expenses::{self, Bill};
use sre_core::food;
use sre_core::galaxy::Galaxy;
use sre_core::lottery;
use sre_core::maintenance::{self, Erased, MaintenanceReport};
use sre_core::masters::Title;
use sre_core::message::{self, Message};
use sre_core::news::{self, News, NewsKind};
use sre_core::notice::{self, Notice};
use sre_core::pirate::{self, Pirate};
use sre_core::rng::Rng;
use sre_core::trade::{self, Deal};
use sre_core::turn;
use sre_store::{GalaxyDb, Shared};
use sre_ui::i18n::name;
use sre_ui::{Console, Term, t};

use crate::error::Result;
use crate::screens;

const MAX_NAME_LENGTH: usize = 30;
const MIN_NAME_LENGTH: usize = 3;

#[derive(Debug)]
pub struct Session<'a, T: Term> {
    pub(crate) console: Console<'a, T>,
    pub(crate) db: GalaxyDb,
    pub(crate) galaxy: Galaxy,
    /// All empires, by slot.
    pub(crate) empires: Vec<Empire>,
    /// The player's empire in `empires`.
    pub(crate) player: Option<usize>,
    pub(crate) rng: Rng,
    pub(crate) bonds: Vec<Bond>,
    pub(crate) notices: Vec<Notice>,
    pub(crate) deals: Vec<Deal>,
    pub(crate) missions: Vec<Mission>,
    pub(crate) pirates: Vec<Pirate>,
    pub(crate) messages: Vec<Message>,
    pub(crate) news: Vec<News>,
    login: String,
    pub(crate) now: i64,
    allowance_checked: bool,
    /// The messages are read once, at the first turn of a session.
    messages_read: bool,
    /// Set when an attack goes ahead (`attack_menu`).
    pub(crate) attack_made: bool,
    /// Where the daily maintenance copies the galaxy; none in tests.
    pub(crate) backup: Option<std::path::PathBuf>,
}

impl<'a, T: Term> Session<'a, T> {
    pub fn new(console: Console<'a, T>, db: GalaxyDb, login: String, now: i64) -> Result<Self> {
        let state = db.load()?;
        let mut session = Session {
            console,
            db,
            galaxy: state.galaxy,
            empires: state.empires,
            player: None,
            rng: Rng::from_state(state.rng),
            bonds: state.bonds,
            notices: state.notices,
            deals: state.deals,
            missions: state.missions,
            pirates: state.pirates,
            messages: state.messages,
            news: state.news,
            login,
            now,
            allowance_checked: false,
            messages_read: false,
            attack_made: false,
            backup: None,
        };
        session.find_player();
        Ok(session)
    }

    fn find_player(&mut self) {
        self.player = self.empires.iter().position(|e| e.owner == self.login);
    }

    /// Saves the galaxy, the RNG, the bonds and notices, and the player's
    /// empire in one transaction.
    pub(crate) fn save(&mut self) -> Result<()> {
        let empires: Vec<&Empire> = self.player.map(|i| &self.empires[i]).into_iter().collect();
        self.db.save_with(
            &self.galaxy,
            &empires,
            Some(Shared {
                bonds: &self.bonds,
                notices: &self.notices,
                deals: &self.deals,
                missions: &self.missions,
                pirates: &self.pirates,
                messages: &self.messages,
                news: &self.news,
            }),
            self.rng.state(),
        )?;
        Ok(())
    }

    /// The same with every empire (a rule changed others than the player's).
    pub(crate) fn save_all(&mut self) -> Result<()> {
        let empires: Vec<&Empire> = self.empires.iter().collect();
        self.db.save_with(
            &self.galaxy,
            &empires,
            Some(Shared {
                bonds: &self.bonds,
                notices: &self.notices,
                deals: &self.deals,
                missions: &self.missions,
                pirates: &self.pirates,
                messages: &self.messages,
                news: &self.news,
            }),
            self.rng.state(),
        )?;
        Ok(())
    }

    pub fn run(&mut self) -> Result<()> {
        self.maintenance()?;
        self.console.newline();
        self.console
            .line(&t!("session-welcome", galaxy = name(&self.galaxy.name)));
        if self.player.is_none() {
            self.create_empire()?;
            if self.player.is_none() {
                return Ok(());
            }
        }
        self.galaxy_menu()
    }

    /// Inside the lock, before anything else (`5680:0c52`).
    pub(crate) fn maintenance(&mut self) -> Result<()> {
        if maintenance::daily_due(&self.galaxy, self.now)
            && let Some(path) = self.backup.clone()
        {
            // The galaxy as it was, before the day's changes.
            self.console.line(&t!("maintenance-backups"));
            self.db.backup_to(&path)?;
        }
        pirate::ensure_teams(&mut self.pirates, self.now, &mut self.rng);
        let report = maintenance::run(
            &mut self.galaxy,
            &mut self.empires,
            &mut self.pirates,
            &mut self.news,
            self.now,
            &mut self.rng,
        );
        if report.hours > 0 {
            self.console.line(&t!("maintenance-hourly"));
        }
        if report.daily {
            self.console.line(&t!("maintenance-daily"));
        }
        for (empire, reason) in &report.erased {
            // The news of the day (`5680:1f8f`).
            let kind = match reason {
                Erased::Collapsed => NewsKind::Collapsed(empire.name.clone()),
                Erased::Inactive => NewsKind::Erased {
                    empire: empire.name.clone(),
                    days: maintenance::INACTIVE_TIMEOUT_DAYS,
                },
            };
            news::report(&mut self.news, &self.galaxy, self.now, kind);
            bonds::forget_empire(empire.number, &mut self.bonds, &mut self.empires);
            trade::forget_empire(empire.number, &mut self.deals);
            self.missions
                .retain(|m| m.sender != empire.number && m.target != empire.number);
            self.notices.retain(|n| n.recipient != empire.number);
            pirate::forget_empire(&mut self.pirates, empire.number);
            message::forget_empire(&mut self.messages, &mut self.empires, empire.number);
            sre_core::covert::forget_empire(&mut self.empires, empire.number);
            self.db.delete_empire(empire.number)?;
        }
        if report.daily {
            trade::expire(&mut self.deals);
        }
        message::expire(&mut self.messages, self.now);
        self.daily_news(&report);
        self.find_player();
        self.save_all()
    }

    pub(crate) fn empire_name(&self, slot: usize) -> String {
        self.empires
            .iter()
            .find(|e| e.number == slot)
            .map_or_else(|| "?".to_string(), |e| name(&e.name))
    }

    /// The day's news of the Masters and the interest rate (`5680:0c52`).
    fn daily_news(&mut self, report: &MaintenanceReport) {
        let mut items = Vec::new();
        if let Some(masters) = &report.masters {
            let bonus = masters.solar_bonus;
            match masters.solar {
                Title::New(slot) | Title::Again(slot) => items.push(NewsKind::SolarMaster {
                    empire: self.plain_name(slot),
                    again: matches!(masters.solar, Title::Again(_)),
                    bonus,
                }),
                Title::None => {}
            }
            match masters.planet {
                Title::New(slot) | Title::Again(slot) => items.push(NewsKind::PlanetMaster {
                    empire: self.plain_name(slot),
                    again: matches!(masters.planet, Title::Again(_)),
                }),
                Title::None => {}
            }
            // RE-CHECK(string): the original's news for a Weapons Master
            // keeping the title is not found; the remake says nothing
            // [orig 5680:191c]
            if let Title::New(slot) = masters.weapons {
                items.push(NewsKind::WeaponsMaster {
                    empire: self.plain_name(slot),
                    pacts_lost: masters.pacts_lost,
                });
            }
        }
        if let Some(change) = report.interest {
            items.push(NewsKind::Interest {
                change,
                rate: self.galaxy.interest_rate,
            });
        }
        for item in items {
            news::report(&mut self.news, &self.galaxy, self.now, item);
        }
    }

    /// Adds an item to today's news.
    pub(crate) fn news(&mut self, kind: NewsKind) {
        news::report(&mut self.news, &self.galaxy, self.now, kind);
    }

    /// An empire's name as the news keeps it (no highlight).
    pub(crate) fn plain_name(&self, slot: usize) -> String {
        self.empires
            .iter()
            .find(|e| e.number == slot)
            .map_or_else(|| "?".to_string(), |e| e.name.clone())
    }

    /// The Super Daily Lottery at the session start (`55e6:001d`): the last
    /// draw's winner, then tickets for the next one (`55e6:0713`).
    fn lottery(&mut self) -> Result<()> {
        let slot = self.empire().number;
        if let Some(winner) = self.galaxy.lottery_winner {
            let prize = self.galaxy.lottery_prize;
            self.console.newline();
            if winner == slot {
                self.console.line(&t!("lottery-you-won"));
                self.console
                    .line(&t!("lottery-prize-banked", credits = prize));
            } else {
                let who = self.empire_name(winner);
                self.console.line(&t!(
                    "maintenance-lottery-won",
                    empire = who,
                    credits = prize
                ));
            }
        }
        if !self.console.ask_yes_no(&t!("lottery-buy-ask"), false)? {
            return Ok(());
        }
        let index = self.index();
        let max = lottery::max_tickets(&self.empires[index], &self.galaxy);
        self.console.line(&t!(
            "lottery-have",
            tickets = self.empires[index].lottery_tickets
        ));
        self.console.line(&t!(
            "lottery-jackpot",
            credits = lottery::jackpot(self.galaxy.lottery_tickets)
        ));
        let prompt = t!("lottery-how-many", price = lottery::TICKET_PRICE, max = max);
        let count = self.console.ask_amount(&prompt, 0, max.into())? as i32;
        if count > 0
            && lottery::buy_tickets(&mut self.empires[index], &mut self.galaxy, count).is_ok()
        {
            self.console.line(&t!("lottery-bought", tickets = count));
            self.save()?;
        }
        Ok(())
    }

    fn create_empire(&mut self) -> Result<()> {
        self.console.newline();
        self.console.title(&t!("create-title"));
        let Some(slot) =
            (0..sre_core::MAX_EMPIRES).find(|slot| self.empires.iter().all(|e| e.number != *slot))
        else {
            self.console.line(&t!("create-full"));
            return Ok(());
        };
        loop {
            let typed = self
                .console
                .ask_text(&t!("create-prompt"), MAX_NAME_LENGTH)?;
            let typed = typed.trim().to_string();
            if typed.is_empty() {
                self.console.line(&t!("create-none"));
                return Ok(());
            }
            if !typed.chars().any(char::is_alphabetic) {
                self.console.line(&t!("create-symbols"));
                continue;
            }
            if typed.chars().count() < MIN_NAME_LENGTH {
                self.console.line(&t!("create-longer"));
                continue;
            }
            // RE-CHECK(flow): the original also refuses names "similar" to
            // an existing one; its rule is not transcribed [orig 6923:0128]
            if let Some(taken) = self
                .empires
                .iter()
                .find(|e| e.name.to_lowercase() == typed.to_lowercase())
            {
                let taken = name(&taken.name);
                self.console.line(&t!("create-used", empire = taken));
                continue;
            }
            if !self
                .console
                .ask_yes_no(&t!("create-confirm", empire = name(&typed)), true)?
            {
                continue;
            }
            let mut empire = Empire::new(slot, &self.galaxy.settings, self.now);
            empire.name = typed.clone();
            empire.owner = self.login.clone();
            self.empires.push(empire);
            self.empires.sort_by_key(|e| e.number);
            self.find_player();
            self.console.line(&t!("create-done", empire = name(&typed)));
            return self.save();
        }
    }

    fn galaxy_menu(&mut self) -> Result<()> {
        loop {
            self.console.newline();
            self.console.title(&t!("menu-galaxy"));
            for line in [
                t!("menu-new-news"),
                t!("menu-daily-news"),
                t!("menu-play"),
                t!("menu-status"),
                t!("menu-read-messages"),
                t!("menu-send-messages"),
                t!("menu-scores"),
                t!("menu-diplomacy"),
                t!("menu-quit"),
            ] {
                self.console.line(&line);
            }
            match self
                .console
                .ask_choice(&t!("menu-which"), "23456789Q", b'4')?
            {
                b'2' => self.new_news()?,
                b'3' => self.daily_news_menu()?,
                b'4' => self.play()?,
                b'5' => {
                    let empire = self.empire().clone();
                    screens::status(&mut self.console, &empire, turn::turns_left(&empire));
                }
                b'6' => self.read_messages(false)?,
                b'7' => {
                    self.send_message()?;
                }
                b'8' => screens::scores(&mut self.console, &self.empires),
                b'9' => self.diplomacy()?,
                _ => return Ok(()),
            }
        }
    }

    /// The player's empire's index in `empires`.
    pub(crate) fn index(&self) -> usize {
        self.player.expect("a session plays an empire")
    }

    pub(crate) fn empire(&mut self) -> &mut Empire {
        let index = self.index();
        &mut self.empires[index]
    }

    fn play(&mut self) -> Result<()> {
        let now = self.now;
        maintenance::mark_played(self.empire(), now);
        if !self.allowance_checked {
            // Once per session, before the first turn (1e7b:0f61).
            self.allowance_checked = true;
            let index = self.player.expect("a session plays an empire");
            if let Some(credits) = turn::start_session(&mut self.empires[index], &mut self.galaxy)
                && credits > 0
            {
                self.console
                    .line(&t!("session-allowance", credits = credits));
            }
            self.save()?;
            self.lottery()?;
        }
        if !self.messages_read {
            // Before the turns (`1e7b:0731` calls 58b5:1eb3).
            self.messages_read = true;
            self.read_messages(true)?;
        }
        self.save()?;
        loop {
            let empire = self.empire();
            if turn::turns_left(empire) <= 0 && empire.turn_step == TurnStep::None {
                let (turns, days) = (
                    self.galaxy.settings.turns_per_interval,
                    self.galaxy.settings.days_per_interval,
                );
                self.console.line(&t!("session-no-turns"));
                self.console
                    .line(&t!("session-turns-every", turns = turns, days = days));
                return Ok(());
            }
            self.play_turn()?;
            if turn::turns_left(self.empire()) <= 0
                || !self.console.ask_yes_no(&t!("session-continue"), true)?
            {
                screens::scores(&mut self.console, &self.empires);
                return Ok(());
            }
        }
    }

    /// One turn, resumed after the last step saved.
    fn play_turn(&mut self) -> Result<()> {
        let index = self.index();
        let resumed = self.empires[index].turn_step != TurnStep::None;
        if resumed {
            self.console.line(&t!("session-resume"));
        }
        // Step 1: the status screen, then (steps 2..10) the start of the
        // turn and production.
        let empire = self.empires[index].clone();
        screens::status(&mut self.console, &empire, turn::turns_left(&empire) - 1);
        if !resumed {
            // Step 4: treaty news and trade deals. Nothing is saved before
            // production: a turn broken off here asks again.
            self.treaty_news()?;
            self.trade_news()?;
            turn::start(&mut self.empires[index], &self.galaxy);
            // Step 5: investments (the bonds due), then step 6: what
            // happened while the player was away.
            let matured = bonds::mature(
                &mut self.empires,
                index,
                &mut self.galaxy,
                &mut self.bonds,
                &mut self.notices,
                self.now,
            );
            self.show_matured(&matured);
            self.missions_arrive()?;
            let news = notice::take_for(&mut self.notices, empire.number);
            self.show_notices(&news);

            let others: Vec<Empire> = self
                .empires
                .iter()
                .filter(|e| e.number != empire.number)
                .cloned()
                .collect();
            let others: Vec<&Empire> = others.iter().collect();
            let report = turn::produce(&mut self.empires[index], &others, &mut self.rng);
            screens::production(&mut self.console, &report);
            // Issuers of the bonds paid have changed too.
            self.save_all()?;
            // Step 9: a turn broken off here goes on without them.
            self.events()?;
            self.save_all()?;
        }

        if self.empire().turn_step == TurnStep::Produced {
            self.pay_expenses()?;
            self.save()?;
        }
        if self.empire().turn_step == TurnStep::BillPaid {
            self.food_market()?;
            self.feed()?;
            self.save()?;
        }
        if self.empire().turn_step == TurnStep::Fed {
            // Step 14: covert operations, step 15: the Solar Bank, then
            // step 16: Government Spending.
            self.covert_menu()?;
            self.bank()?;
            self.government_spending()?;
            // Step 17: the double agents.
            self.double_agents()?;
            // Steps 18..20: attack, trade or write, until None.
            self.end_of_turn_menu()?;
            turn::finish_spending(self.empire());
            self.save()?;
        }
        self.finish_turn()?;
        self.save()
    }

    /// Steps 18..20 (`1e7b:09c1..0dc7`; "the game asks the user whether
    /// they want to do attacks, trading, or messages at the end of each
    /// turn", 0.993b): until None. One attack per turn; trading only out of
    /// protection. Keys 1..7 go straight to that attack.
    fn end_of_turn_menu(&mut self) -> Result<()> {
        let can_trade = self.empire().turn >= 0;
        let mut can_attack = true;
        // Resource Messages: yes.
        let can_message = true;
        loop {
            let choices = [can_attack, can_trade, can_message];
            let count = choices.iter().filter(|c| **c).count();
            if count == 0 {
                return Ok(());
            }
            self.console.newline();
            let key = if count == 1 {
                let (question, key) = if can_attack {
                    (t!("turn-end-only-attack"), b'A')
                } else if can_trade {
                    (t!("turn-end-only-trade"), b'T')
                } else {
                    (t!("turn-end-only-message"), b'M')
                };
                if self.console.ask_yes_no(&question, false)? {
                    key
                } else {
                    b'N'
                }
            } else {
                let mut items = Vec::new();
                // N, and Q as everywhere in the remake, end the menu.
                let mut keys = String::from("NQ0");
                if can_attack {
                    items.push(t!("turn-end-attack"));
                    keys += "A1234567";
                }
                if can_trade {
                    items.push(t!("turn-end-trade"));
                    keys.push('T');
                }
                if can_message {
                    items.push(t!("turn-end-message"));
                    keys.push('M');
                }
                let prompt = t!("turn-end-ask", choices = items.join(", "));
                self.console.ask_choice(&prompt, &keys, b'N')?
            };
            match key {
                b'N' | b'Q' | b'0' => return Ok(()),
                b'T' => self.trade()?,
                b'M' => {
                    self.send_message()?;
                }
                b'A' => can_attack = !self.attack_menu(None)?,
                choice => can_attack = !self.attack_menu(Some(choice))?,
            }
        }
    }

    /// Turn step 11: the yearly bill.
    fn pay_expenses(&mut self) -> Result<()> {
        let bill = expenses::bill(&self.empires[self.index()], &self.galaxy);
        loop {
            let money = self.empire().money;
            self.console.newline();
            self.console
                .line(&t!("expenses-total", bill = bill.total(), money = money));
            // RE-CHECK(flow): the offer is assumed to come when the money
            // does not cover the bill [orig 5e47:0b9f]
            if bill.total() > money && self.console.ask_yes_no(&t!("expenses-visit-bank"), false)? {
                self.bank()?;
                continue;
            }
            let paid = if self.console.ask_yes_no(&t!("expenses-automatic"), true)? {
                expenses::automatic_payment(&bill, money)
            } else {
                self.ask_each_line(&bill, money)?
            };
            if bill.underpaid_by(&paid)
                && self.console.ask_yes_no(&t!("expenses-reconsider"), true)?
            {
                continue;
            }
            let index = self.player.expect("a session plays an empire");
            turn::pay_bill(
                &mut self.empires[index],
                &mut self.galaxy,
                &bill,
                &paid,
                &mut self.rng,
            );
            return Ok(());
        }
    }

    fn ask_each_line(&mut self, bill: &Bill, money: i32) -> Result<Bill> {
        let mut left = i64::from(money.max(0));
        let mut ask = |console: &mut Console<'a, T>, text: String, amount: i32, most: i32| {
            if amount <= 0 {
                return Ok::<i32, crate::error::AppError>(0);
            }
            console.line(&text);
            let paid = console.ask_amount(
                &t!("expenses-pay"),
                i64::from(amount).min(left),
                i64::from(most).min(left),
            )?;
            left -= paid;
            Ok(paid as i32)
        };
        let c = &mut self.console;
        Ok(Bill {
            planets: ask(
                c,
                t!("expenses-planets", credits = bill.planets),
                bill.planets,
                bill.planets,
            )?,
            loan: ask(
                c,
                t!("expenses-loan", credits = bill.loan),
                bill.loan,
                bill.loan,
            )?,
            military: ask(
                c,
                t!("expenses-military", credits = bill.military),
                bill.military,
                bill.military,
            )?,
            violence: ask(
                c,
                t!("expenses-violence", credits = bill.violence),
                bill.violence,
                bill.violence,
            )?,
            effectiveness: ask(
                c,
                t!("expenses-effectiveness", credits = bill.effectiveness),
                bill.effectiveness,
                bill.effectiveness.saturating_mul(3) / 2,
            )?,
            // Donating more than asked buys the Coordinator's favor.
            donation: ask(
                c,
                t!("expenses-donation", credits = bill.donation),
                bill.donation,
                money.max(0),
            )?,
        })
    }

    /// Turn step 12, first part: the Solar Food Market. The prices are set
    /// when the market opens.
    fn food_market(&mut self) -> Result<()> {
        let index = self.player.expect("a session plays an empire");
        let prices = food::prices(&self.empires[index], &self.galaxy);
        self.console.newline();
        self.console.line(&t!("market-welcome"));
        loop {
            let demand = screens::demand_word(food::demand(prices.buy));
            self.console.line(&t!(
                "market-available",
                megatons = self.galaxy.food_market,
                demand = name(&demand)
            ));
            self.console
                .line(&t!("market-stock", megatons = self.empires[index].food));
            let result = match self
                .console
                .ask_choice(&t!("market-choice"), "BSVC", b'C')?
            {
                b'B' => {
                    let empire = &self.empires[index];
                    let max = food::max_purchase(empire, &self.galaxy, &prices);
                    let suggested = food::suggested_purchase(empire, &self.galaxy, &prices);
                    let prompt = t!("market-buy", price = prices.buy, max = max);
                    let amount = self
                        .console
                        .ask_amount(&prompt, suggested.into(), max.into())?;
                    food::buy(
                        &mut self.empires[index],
                        &mut self.galaxy,
                        &prices,
                        amount as i32,
                    )
                }
                b'S' => {
                    let max = self.empires[index].food.max(0);
                    let prompt = t!("market-sell", price = prices.sell, max = max);
                    let amount = self.console.ask_amount(&prompt, 0, max.into())?;
                    food::sell(
                        &mut self.empires[index],
                        &mut self.galaxy,
                        &prices,
                        amount as i32,
                    )
                }
                b'V' => {
                    // The prices stay those of the market's opening.
                    self.bank()?;
                    continue;
                }
                _ => return Ok(()),
            };
            match result {
                Ok(()) => self.save()?,
                Err(_) => self.console.line(&t!("market-refused")),
            }
        }
    }

    /// Turn step 12, second part: feeding the people, then the army.
    fn feed(&mut self) -> Result<()> {
        loop {
            let empire = self.empire();
            let need = food::needs(empire);
            let stock = empire.food.max(0);
            self.console.newline();
            self.console
                .line(&t!("feed-people", megatons = need.people));
            let to_people = self.console.ask_amount(
                &t!("feed-give"),
                need.people.min(stock).into(),
                stock.into(),
            )? as i32;
            let mut to_army = 0;
            if need.army > 0 {
                let left = stock - to_people;
                self.console.line(&t!("feed-army", megatons = need.army));
                to_army = self.console.ask_amount(
                    &t!("feed-give"),
                    need.army.clamp(0, left).into(),
                    left.into(),
                )? as i32;
            }
            if to_people < need.people || to_army < need.army {
                self.console.line(&t!("feed-warning"));
                if self.console.ask_yes_no(&t!("feed-reconsider"), true)? {
                    continue;
                }
            }
            turn::feed(self.empire(), to_people, to_army);
            return Ok(());
        }
    }

    /// Steps 22..27, and the Coordinator's offer after a civil war.
    fn finish_turn(&mut self) -> Result<()> {
        if turn::turns_left(self.empire()) == 1 {
            self.console.line(&t!("session-last-turn"));
        }
        let index = self.player.expect("a session plays an empire");
        let end = turn::finish(&mut self.empires[index], &mut self.galaxy, &mut self.rng);
        screens::population(&mut self.console, &end.population);
        if let Some(war) = &end.civil_war {
            let planets_left = self.empires[index].planets.total();
            screens::civil_war(&mut self.console, war, planets_left);
            // `44e1:0f52`: with News.CivilWar, above 30 % of the planets.
            if news::CIVIL_WAR
                && matches!(war.uprising, civil_war::Uprising::CivilWar(_))
                && war.percent > 30
            {
                let empire = self.empires[index].name.clone();
                self.news(NewsKind::CivilWar(empire));
            }
            if war.aid_offered && self.console.ask_yes_no(&t!("civil-war-aid"), true)? {
                let credits = civil_war::accept_aid(&mut self.empires[index]);
                self.console
                    .line(&t!("civil-war-aid-received", credits = credits));
                self.console.line(&t!("civil-war-aid-luck"));
            }
        }
        screens::desertions(&mut self.console, &end.deserted);
        // Step 28: the day's Masters.
        for (master, key) in [
            (self.galaxy.planet_master, "planet"),
            (self.galaxy.solar_master, "solar"),
            (self.galaxy.weapons_master, "weapons"),
        ] {
            if let Some(slot) = master {
                let who = self.empire_name(slot);
                self.console.line(&match key {
                    "planet" => t!("today-planet-master", empire = who),
                    "solar" => t!("today-solar-master", empire = who),
                    _ => t!("today-weapons-master", empire = who),
                });
            }
        }
        self.console.newline();
        Ok(())
    }
}
