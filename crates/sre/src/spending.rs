//! Government Spending, turn step 16 (`docs/game/buysell.md`).

use sre_core::planets::PlanetType;
use sre_core::production;
use sre_core::spending::{self, CommandShip, Item, Offer};
use sre_core::turn;
use sre_ui::format::{color, number};
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::error::Result;
use crate::screens::planet_name;
use crate::session::Session;

/// The item's name on the screen ("Soldiers").
fn menu_name(item: Item) -> String {
    match item {
        Item::Soldiers => t!("spend-item-soldiers"),
        Item::Fighters => t!("spend-item-fighters"),
        Item::DefenseStations => t!("spend-item-defense-stations"),
        Item::Generals => t!("spend-item-generals"),
        Item::CommandShip => t!("spend-item-command-ship"),
        Item::Planets => t!("spend-item-planets"),
        Item::Agents => t!("spend-item-agents"),
        Item::HeavyCruisers => t!("spend-item-heavy-cruisers"),
        Item::Carriers => t!("spend-item-carriers"),
    }
}

/// The item's name in a sentence ("soldiers"), for `count` of them.
fn unit_name(item: Item, count: i64) -> String {
    match item {
        Item::Soldiers => t!("unit-soldier", count = count),
        Item::Fighters => t!("unit-fighter", count = count),
        Item::DefenseStations => t!("unit-defense-station", count = count),
        Item::Generals => t!("unit-general", count = count),
        Item::CommandShip => t!("unit-command-ship", count = count),
        Item::Planets => t!("unit-planet", count = count),
        Item::Agents => t!("unit-agent", count = count),
        Item::HeavyCruisers => t!("unit-heavy-cruiser", count = count),
        Item::Carriers => t!("unit-carrier", count = count),
    }
}

fn pad(text: &str, width: usize) -> String {
    let padding = width.saturating_sub(text.chars().count());
    format!("{text}{}", " ".repeat(padding))
}

/// "[1] Soldiers            140        0"
fn item_line(key: char, label: &str, price: i32, owned: &str) -> String {
    let price_text = price.to_string();
    format!(
        "{}[{key}] {}{}{}{}{}{}{}",
        color::MENU_KEY,
        color::MENU_ITEM,
        pad(label, 20),
        color::NORMAL,
        " ".repeat(8usize.saturating_sub(price_text.len())),
        number(price.into()),
        " ".repeat(9usize.saturating_sub(owned.len())),
        name(owned),
    )
}

/// "[P] Petroleum              12": a planet type and how many the
/// empire owns.
fn planet_line(key: char, label: &str, owned: i32) -> String {
    let owned = owned.to_string();
    format!(
        "{}[{key}] {}{}{}{}{}",
        color::MENU_KEY,
        color::MENU_ITEM,
        pad(label, 20),
        color::NORMAL,
        " ".repeat(8usize.saturating_sub(owned.len())),
        name(&owned),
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
    pub(crate) fn government_spending(&mut self) -> Result<()> {
        loop {
            let empire = self.empire().clone();
            self.console.newline();
            self.console.title(&t!("spend-title"));
            self.console.line(&t!("spend-header"));
            for (i, item) in Item::ALL.into_iter().enumerate() {
                let owned = spending::owned(item, &empire);
                let owned = if item == Item::CommandShip {
                    format!("{owned}%")
                } else {
                    owned.to_string()
                };
                let price = spending::buy_price(item, &empire, &self.galaxy);
                let key = char::from(b'1' + i as u8);
                self.console
                    .line(&item_line(key, &menu_name(item), price, &owned));
            }
            self.console.line(&menu_entry('S', &t!("spend-sell")));
            let turns = (turn::turns_left(&empire) - 1).max(0);
            self.console.line(&t!(
                "spend-money-turns",
                money = empire.money,
                turns = turns
            ));
            let choice = self
                .console
                .ask_choice(&t!("spend-which"), "123456789SQ", b'Q')?;
            match choice {
                b'Q' => return Ok(()),
                b'S' => self.selling()?,
                key => self.buy(Item::ALL[usize::from(key - b'1')])?,
            }
        }
    }

    fn buy(&mut self, item: Item) -> Result<()> {
        match item {
            Item::CommandShip => return self.command_ship(),
            Item::Planets => return self.colonize(),
            _ => {}
        }
        let index = self.index();
        let max = match spending::offer(item, &self.empires[index], &self.galaxy) {
            Offer::UpTo(max) => max,
            Offer::NeedGovernmentPlanets => {
                self.console.line(&if item == Item::Generals {
                    t!("spend-generals-room")
                } else {
                    t!("spend-agents-room")
                });
                return Ok(());
            }
            _ => {
                let units = unit_name(item, 2);
                self.console.line(&t!("spend-cannot-afford", item = units));
                return Ok(());
            }
        };
        let prompt = t!("spend-buy", item = unit_name(item, 2), max = max);
        let count = self.console.ask_amount(&prompt, 0, max.into())? as i32;
        if count > 0 && spending::buy(item, &mut self.empires[index], &self.galaxy, count).is_ok() {
            self.save()?;
        }
        Ok(())
    }

    fn command_ship(&mut self) -> Result<()> {
        let galaxy = self.galaxy.clone();
        let result = spending::buy_command_ship(self.empire(), &galaxy);
        self.console.line(&match result {
            CommandShip::AlreadyComplete => t!("ship-complete"),
            CommandShip::CannotAfford => t!("ship-cannot-afford"),
            CommandShip::Started => t!("ship-started"),
            CommandShip::Strengthened => t!("ship-added"),
        });
        if matches!(result, CommandShip::Started | CommandShip::Strengthened) {
            self.save()?;
        }
        Ok(())
    }

    /// Asks for a planet type by its letter (`PETFROGUSA`), each listed
    /// with how many the empire owns; Q or Enter = none.
    fn ask_planet_type(&mut self) -> Result<Option<PlanetType>> {
        let planets = self.empire().planets.clone();
        for planet_type in PlanetType::ALL {
            let entry = planet_line(
                planet_type.letter(),
                &planet_name(planet_type),
                planets.count(planet_type),
            );
            self.console.line(&entry);
        }
        let key = self
            .console
            .ask_choice(&t!("planets-which"), "PETFROGUSAQ", b'Q')?;
        Ok(PlanetType::from_letter(char::from(key)))
    }

    fn colonize(&mut self) -> Result<()> {
        self.console.newline();
        self.console.title(&t!("planets-title"));
        if self.galaxy.planets_market <= 0 {
            self.console.line(&t!("planets-none"));
            return Ok(());
        }
        self.console.line(&t!(
            "planets-available",
            planets = self.galaxy.planets_market
        ));
        if self.galaxy.settings.planets_per_turn >= 0 {
            let limit = self.galaxy.settings.planets_per_turn;
            self.console.line(&t!("planets-per-turn", planets = limit));
        }
        let oil = production::oil_price(self.empires.iter());
        let empire = self.empire().clone();
        self.console.line(&t!(
            "planets-earnings",
            ore = empire.planets[PlanetType::Ore].current_production,
            tourism = empire.planets[PlanetType::Tourism].current_production,
            petroleum = oil
        ));
        // The price and the most planets are set once for the visit
        // (`61a6:0b7f`); the player buys types until that most is spent.
        let price = spending::buy_price(Item::Planets, &empire, &self.galaxy);
        let mut max = match spending::offer(Item::Planets, &empire, &self.galaxy) {
            Offer::UpTo(max) => max,
            Offer::NoPlanetsAvailable => {
                self.console.line(&t!("planets-none"));
                return Ok(());
            }
            _ => {
                let units = unit_name(Item::Planets, 2);
                self.console.line(&t!("spend-cannot-afford", item = units));
                return Ok(());
            }
        };
        while max > 0 {
            let Some(planet_type) = self.ask_planet_type()? else {
                return Ok(());
            };
            let count =
                self.console
                    .ask_amount(&t!("planets-how-many", max = max), 0, max.into())?
                    as i32;
            if count > 0 {
                let index = self.index();
                spending::colonize_at(
                    &mut self.empires[index],
                    &mut self.galaxy,
                    planet_type,
                    count,
                    price,
                );
                self.save()?;
                max -= count;
            }
        }
        Ok(())
    }

    fn selling(&mut self) -> Result<()> {
        loop {
            let empire = self.empire().clone();
            self.console.newline();
            self.console.title(&t!("sell-title"));
            self.console.line(&t!("spend-header"));
            let mut keys = String::new();
            for (i, item) in Item::ALL.into_iter().enumerate() {
                let key = char::from(b'1' + i as u8);
                if item == Item::Planets {
                    self.console.line(&menu_entry(key, &t!("release-title")));
                } else if item.sellable() {
                    let price = spending::sell_price(item, &empire, &self.galaxy);
                    let owned = spending::owned(item, &empire).to_string();
                    self.console
                        .line(&item_line(key, &menu_name(item), price, &owned));
                } else {
                    continue;
                }
                keys.push(key);
            }
            self.console.line(&menu_entry('B', &t!("sell-buy")));
            self.console.line(&t!("spend-money", money = empire.money));
            keys.push_str("BQ");
            let choice = self.console.ask_choice(&t!("spend-which"), &keys, b'B')?;
            if choice == b'B' || choice == b'Q' {
                return Ok(());
            }
            let item = Item::ALL[usize::from(choice - b'1')];
            if item == Item::Planets {
                self.release()?;
                continue;
            }
            if spending::owned(item, &empire) <= 0 {
                let units = unit_name(item, 2);
                self.console.line(&t!("sell-none", item = units));
                continue;
            }
            let max = spending::max_sale(item, &empire, &self.galaxy);
            let prompt = t!("sell-how-many", item = unit_name(item, 2), max = max);
            let count = self.console.ask_amount(&prompt, 0, max.into())? as i32;
            let index = self.index();
            if count > 0
                && spending::sell(item, &mut self.empires[index], &self.galaxy, count).is_ok()
            {
                self.save()?;
            }
        }
    }

    fn release(&mut self) -> Result<()> {
        self.console.newline();
        self.console.title(&t!("release-title"));
        self.console.line(&t!("release-no-money"));
        let Some(planet_type) = self.ask_planet_type()? else {
            return Ok(());
        };
        let max = self.empire().planets.count(planet_type);
        let count =
            self.console
                .ask_amount(&t!("planets-how-many", max = max), 0, max.into())? as i32;
        let index = self.player.expect("a session plays an empire");
        if count > 0
            && spending::release_planets(
                &mut self.empires[index],
                &mut self.galaxy,
                planet_type,
                count,
            )
            .is_ok()
        {
            self.save()?;
        }
        Ok(())
    }
}
