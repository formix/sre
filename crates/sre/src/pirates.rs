//! The pirate teams in the attack menu: Pirate Raid (`5fdf:0297`) and Spy
//! on Pirates (`5fdf:19d9`; `docs/game/attacks.md`).

use sre_core::news::{self, NewsKind, PirateName};
use sre_core::pirate::{self, Pirate, RaidFleet};
use sre_ui::format::color;
use sre_ui::{Console, Term, t};

use crate::attacks::{losses, menu_entry};
use crate::error::Result;
use crate::session::Session;

/// A team's name, in its color (`4b5f:0c38`, `4b5f:0ced`).
pub(crate) fn pirate_name(pirate: &Pirate) -> String {
    team_name(PirateName {
        first_word: pirate.first_word,
        second_word: pirate.second_word,
        color: pirate.color,
    })
}

/// The same from the words and color (as the news keeps them).
pub(crate) fn team_name(pirate: PirateName) -> String {
    let first = match pirate.first_word {
        0 => t!("pirate-first-0"),
        1 => t!("pirate-first-1"),
        2 => t!("pirate-first-2"),
        3 => t!("pirate-first-3"),
        4 => t!("pirate-first-4"),
        5 => t!("pirate-first-5"),
        6 => t!("pirate-first-6"),
        7 => t!("pirate-first-7"),
        8 => t!("pirate-first-8"),
        9 => t!("pirate-first-9"),
        10 => t!("pirate-first-10"),
        11 => t!("pirate-first-11"),
        12 => t!("pirate-first-12"),
        13 => t!("pirate-first-13"),
        14 => t!("pirate-first-14"),
        15 => t!("pirate-first-15"),
        16 => t!("pirate-first-16"),
        17 => t!("pirate-first-17"),
        _ => t!("pirate-first-18"),
    };
    let second = match pirate.second_word {
        0 => t!("pirate-second-0"),
        1 => t!("pirate-second-1"),
        2 => t!("pirate-second-2"),
        3 => t!("pirate-second-3"),
        4 => t!("pirate-second-4"),
        5 => t!("pirate-second-5"),
        6 => t!("pirate-second-6"),
        7 => t!("pirate-second-7"),
        8 => t!("pirate-second-8"),
        9 => t!("pirate-second-9"),
        10 => t!("pirate-second-10"),
        11 => t!("pirate-second-11"),
        12 => t!("pirate-second-12"),
        13 => t!("pirate-second-13"),
        14 => t!("pirate-second-14"),
        15 => t!("pirate-second-15"),
        _ => t!("pirate-second-16"),
    };
    format!(
        "{}{}{}",
        color::dos(pirate.color),
        t!("pirate-name", first = first, second = second),
        color::NORMAL
    )
}

/// One prompt of the fleet (`5fdf:018a`): the maximum is shown when it is
/// not the suggestion.
fn ask<T: Term>(console: &mut Console<T>, item: String, default: i32, max: i32) -> Result<i32> {
    let prompt = if default == max {
        t!("raid-ask", item = item)
    } else {
        t!("raid-ask-max", item = item, max = max)
    };
    Ok(console.ask_amount(&prompt, default.into(), max.into())? as i32)
}

impl<T: Term> Session<'_, T> {
    /// "Pirate Teams" (`5fdf:0000`): the team to raid, by number.
    fn choose_team(&mut self) -> Result<Option<usize>> {
        if self.pirates.is_empty() {
            self.console.line(&t!("raid-no-teams"));
            return Ok(None);
        }
        self.console.newline();
        self.console.title(&t!("raid-teams-title"));
        for p in &self.pirates {
            let key = char::from(b'0' + p.number as u8);
            self.console.line(&menu_entry(key, &pirate_name(p)));
        }
        let keys: String = self
            .pirates
            .iter()
            .map(|p| char::from(b'0' + p.number as u8))
            .chain(['Q'])
            .collect();
        let key = self.console.ask_choice(&t!("raid-which"), &keys, b'Q')?;
        Ok(self
            .pirates
            .iter()
            .position(|p| char::from(b'0' + p.number as u8) == char::from(key)))
    }

    /// Pirate Raid. Returns whether the raid took place (the attack menu
    /// then ends, `508f:0458`).
    pub(crate) fn pirate_raid(&mut self) -> Result<bool> {
        let Some(team) = self.choose_team()? else {
            return Ok(false);
        };
        let me = self.index();
        let suggested = pirate::raid_defaults(&self.empires[me]);
        let empire = &self.empires[me];
        let (money, soldiers, fighters, cruisers) = (
            empire.money.max(0),
            empire.soldiers,
            empire.fighters,
            empire.heavy_cruisers,
        );
        self.console.newline();
        self.console.line(&t!("raid-fleet"));
        let fleet = RaidFleet {
            credits: ask(
                &mut self.console,
                t!("raid-credits"),
                suggested.credits.clamp(0, money),
                money,
            )?,
            soldiers: ask(&mut self.console, t!("raid-soldiers"), soldiers, soldiers)?,
            fighters: ask(&mut self.console, t!("raid-fighters"), fighters, fighters)?,
            heavy_cruisers: ask(&mut self.console, t!("raid-cruisers"), cruisers, cruisers)?,
        };
        if fleet.soldiers == 0 && fleet.fighters == 0 && fleet.heavy_cruisers == 0 {
            return Ok(false);
        }
        let report = pirate::raid(
            &mut self.empires[me],
            &mut self.pirates[team],
            fleet,
            &mut self.rng,
        );
        let lost = losses(&[
            (
                report.lost_soldiers,
                t!("unit-soldier", count = report.lost_soldiers),
            ),
            (
                report.lost_fighters,
                t!("unit-fighter", count = report.lost_fighters),
            ),
            (
                report.lost_heavy_cruisers,
                t!("unit-heavy-cruiser", count = report.lost_heavy_cruisers),
            ),
        ]);
        let team_name = pirate_name(&self.pirates[team]);
        self.console.newline();
        match report.plunder {
            Some(p) => {
                let how = match report.score {
                    11.. => t!("raid-slaughtered"),
                    9..=10 => t!("raid-crushed"),
                    6..=8 => t!("raid-humiliated"),
                    _ => t!("raid-defeated"),
                };
                self.console
                    .line(&t!("raid-won", units = lost, how = how, pirate = team_name));
                let plunder = losses(&[
                    (p.planets, t!("unit-planet", count = p.planets)),
                    (p.food, t!("unit-food", count = p.food)),
                    (p.soldiers, t!("unit-soldier", count = p.soldiers)),
                    (p.fighters, t!("unit-fighter", count = p.fighters)),
                    (
                        p.defense_stations,
                        t!("unit-defense-station", count = p.defense_stations),
                    ),
                    (
                        p.heavy_cruisers,
                        t!("unit-heavy-cruiser", count = p.heavy_cruisers),
                    ),
                    (p.carriers, t!("unit-carrier", count = p.carriers)),
                    (p.generals, t!("unit-general", count = p.generals)),
                    (p.agents, t!("unit-agent", count = p.agents)),
                    (p.credits, t!("unit-credit", count = p.credits)),
                ]);
                self.console.line(&t!("raid-captured", plunder = plunder));
            }
            None => self
                .console
                .line(&t!("raid-failed", units = lost, pirate = team_name)),
        }
        if news::PIRATE_RAIDS {
            let p = &self.pirates[team];
            let pirate = PirateName {
                first_word: p.first_word,
                second_word: p.second_word,
                color: p.color,
            };
            let empire = self.empires[me].name.clone();
            self.news(NewsKind::Raid {
                empire,
                pirate,
                won: report.plunder.is_some(),
            });
        }
        self.save_all()?;
        Ok(true)
    }

    /// Spy on Pirates: free, and changes nothing (`5fdf:19d9`).
    pub(crate) fn spy_on_pirates(&mut self) {
        self.console.newline();
        self.console.title(&t!("pirate-spy-title"));
        self.console.line(&t!("pirate-spy-header"));
        for p in &self.pirates {
            let label = format!("{}  {}", p.number, pirate_name(p));
            let shown = format!("{}  {}", p.number, strip_name(p));
            let padding = 36usize.saturating_sub(shown.chars().count());
            self.console
                .write(&format!("{label}{}", " ".repeat(padding)));
            self.console.line(&t!(
                "pirate-spy-row",
                planets = p.planet_total(),
                net_worth = p.net_worth()
            ));
        }
    }
}

/// The name as printed, for the column's width.
fn strip_name(pirate: &Pirate) -> String {
    let colored = pirate_name(pirate);
    let mut plain = String::new();
    let mut chars = colored.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else if !matches!(c, '\u{2068}' | '\u{2069}') {
            plain.push(c);
        }
    }
    plain
}
