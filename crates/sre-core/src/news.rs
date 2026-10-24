//! The news (`docs/game/news.md`): what the galaxy's newspaper reports,
//! one day per daily maintenance, kept ten days (`NEWS0..9.MSG`). Items are
//! kept as data and worded when read; the names are those of the day.

use crate::empire::Empire;
use crate::galaxy::Galaxy;
use crate::maintenance::RateChange;
use crate::rng::Rng;

/// Resource `News.FailedCovertOps` (default true): failed covert
/// operations are reported.
pub const FAILED_COVERT_OPS: bool = true;
/// Resource `News.PirateRaids` (default false).
pub const PIRATE_RAIDS: bool = false;
/// Resource `News.CivilWar` (default false): civil wars losing more than
/// 30 % of the planets are reported.
pub const CIVIL_WAR: bool = false;
/// Resource `News.AttackVictim` (default true): the victims are named.
pub const ATTACK_VICTIM: bool = true;

/// Today and the nine days before ("0=Today, or 1-9").
pub const DAYS_KEPT: i64 = 10;

/// The newspaper of the day (Galaxy `+0x3C0`, `5680:0160`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Paper {
    /// 0 after a reset, and 1.
    #[default]
    GalacticStar,
    /// 2: after the Star's bankruptcy.
    FarmerBob,
    /// 3: Centurion Rahad's Galactic Times.
    Rahad,
}

impl Paper {
    pub fn code(self) -> u8 {
        match self {
            Paper::GalacticStar => 1,
            Paper::FarmerBob => 2,
            Paper::Rahad => 3,
        }
    }

    pub fn from_code(code: u8) -> Paper {
        match code {
            2 => Paper::FarmerBob,
            3 => Paper::Rahad,
            _ => Paper::GalacticStar,
        }
    }
}

/// The invasion's verb in the news (`3f61:0209`), by the battle's score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvasionVerb {
    Pulverized,
    Devastated,
    Demolished,
    Invaded,
    Defeated,
    /// The victim has no planets or people left.
    CompletelyDestroyed,
    UnsuccessfullyAttacked,
}

impl InvasionVerb {
    pub fn from_score(score: i32, victim_destroyed: bool) -> InvasionVerb {
        if score <= 0 {
            InvasionVerb::UnsuccessfullyAttacked
        } else if victim_destroyed {
            InvasionVerb::CompletelyDestroyed
        } else {
            match score {
                11.. => InvasionVerb::Pulverized,
                9..=10 => InvasionVerb::Devastated,
                5..=8 => InvasionVerb::Demolished,
                3..=4 => InvasionVerb::Invaded,
                _ => InvasionVerb::Defeated,
            }
        }
    }

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<InvasionVerb> {
        use InvasionVerb::*;
        [
            Pulverized,
            Devastated,
            Demolished,
            Invaded,
            Defeated,
            CompletelyDestroyed,
            UnsuccessfullyAttacked,
        ]
        .get(usize::from(code))
        .copied()
    }
}

/// A pirate team as named in the news (its words and color).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PirateName {
    pub first_word: u8,
    pub second_word: u8,
    pub color: u8,
}

/// One news item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewsKind {
    /// The newspaper's masthead, at the start of the day.
    Masthead(Paper),
    // Farmer Bob's Guide to the Galaxy.
    /// 0 "It looks like a good year for crops.", 1 the space storm, 2 "Eat
    /// your broccoli!"
    Crops(u8),
    /// 0 Arcadian sheep farmers, 2 Regalian Redfoxes, 3 "No news is good
    /// gnus."
    Farm(u8),
    /// "Galactic tollway N's construction may disrupt Unkulian onyx
    /// grazing planets."
    Tollway(i32),
    /// "Centurion Rahad has come out of retirement to take over this news
    /// agency."
    RahadReturns,
    // Centurion Rahad's Galactic Times.
    /// 0 the Yip's weapons, 2 military hardware prices.
    Military(u8),
    /// "Science Station N<letter> is being converted into a military
    /// outpost."
    ScienceStation {
        number: i32,
        letter: char,
    },
    /// "X appears to be a good military target." (the Planet Master)
    MilitaryTarget(String),
    /// "X would be a strong opponent." (the Weapons Master)
    StrongOpponent(String),
    /// "Computer psychohistory models predict that X can be defeated by a
    /// united offense." (the Solar Master)
    UnitedOffense(String),
    /// "All is quiet, unfortunately."
    AllQuiet,
    /// "Centurion Rahad is considering retiring!"
    RahadRetiring,
    // The Galactic Star.
    /// 0 Reko's car, 1 Reko's daughter, 2 Reko's heir.
    Reko(u8),
    /// "Ross Perot denounces the use of free trade agreements."
    Perot,
    /// 0 pirates, 1 bank loans, 2 the lottery, 3 investments.
    Galaxy(u8),
    /// "The Galactic Star is on the verge of bankrupcy.  Can another
    /// newspaper take over?"
    StarBankrupt,
    // The maintenance.
    SolarMaster {
        empire: String,
        again: bool,
        bonus: i32,
    },
    PlanetMaster {
        empire: String,
        again: bool,
    },
    /// "X has been chosen the new Weapons Master!", with ", and lost some
    /// defense pacts" when they ended.
    WeaponsMaster {
        empire: String,
        pacts_lost: bool,
    },
    Interest {
        change: RateChange,
        rate: i16,
    },
    /// "Player X has collapsed!"
    Collapsed(String),
    /// "Empire X erased - inactive for N days."
    Erased {
        empire: String,
        days: i16,
    },
    // Attacks.
    Invasion {
        attacker: String,
        victim: String,
        verb: InvasionVerb,
    },
    /// "X attempted a guerilla invasion of Y." (when discovered)
    Ambush {
        attacker: String,
        victim: String,
    },
    /// "X was hit by X's own nuclear bomb!"
    OwnNuke(String),
    /// "Y was hit by a nuclear bomb traced to X."
    Nuked {
        victim: String,
        attacker: String,
    },
    /// "The ruler of X killed N million of X's own civilians with a
    /// chemical weapon!"
    OwnGas {
        empire: String,
        millions: i32,
    },
    /// "X used chemical weapons to kill innocent civilians in Y."
    Gassed {
        attacker: String,
        victim: String,
    },
    /// "Y was hit by a psionic bomb from X."
    Psionic {
        victim: String,
        attacker: String,
    },
    /// "X raided <team>." / "X attempted to raid <team>, but failed."
    Raid {
        empire: String,
        pirate: PirateName,
        won: bool,
    },
    // Failed covert operations.
    /// "X attempted to aid insurgents in Y!"
    CaughtInsurgents {
        by: String,
        target: String,
    },
    /// "X was caught trying to support dissension in Y."
    CaughtDissension {
        by: String,
        target: String,
    },
    /// "X was caught trying to demoralize troops of Y."
    CaughtDemoralize {
        by: String,
        target: String,
    },
    /// "X was caught trying to take hostages from Y."
    CaughtHostages {
        by: String,
        target: String,
    },
    /// "X attempted to set up Y and Z."
    CaughtSetUp {
        by: String,
        framed: String,
        target: String,
    },
    /// "X has suffered a major civil war!"
    CivilWar(String),
    /// "The game was reset."
    GameReset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    /// The galaxy's news day ([`Galaxy::news_day`]) it belongs to.
    pub day: i64,
    /// Seconds since the epoch.
    pub time: i64,
    pub kind: NewsKind,
}

/// Adds an item to today's news.
pub fn report(news: &mut Vec<News>, galaxy: &Galaxy, now: i64, kind: NewsKind) {
    news.push(News {
        day: galaxy.news_day,
        time: now,
        kind,
    });
}

/// A new day (the daily maintenance's "Updating news files...",
/// `5680:0c52`): yesterday's news moves one day back and the tenth day goes.
pub fn new_day(galaxy: &mut Galaxy, news: &mut Vec<News>) {
    galaxy.news_day += 1;
    let oldest = galaxy.news_day - (DAYS_KEPT - 1);
    news.retain(|n| n.day >= oldest);
}

/// "Daily News": the news of `days_ago` (0 = today), or `None` when that
/// day is not kept ("The news file from N days ago is missing.").
pub fn day<'a>(news: &'a [News], galaxy: &Galaxy, days_ago: i64) -> Option<Vec<&'a News>> {
    let day = galaxy.news_day - days_ago;
    let items: Vec<&News> = news.iter().filter(|n| n.day == day).collect();
    (!items.is_empty()).then_some(items)
}

/// "New News" (`62b0:0964`): every item since the empire last read the
/// news (Empire `+0x2EC`), oldest day first; then that time is now.
pub fn new_since<'a>(news: &'a [News], empire: &mut Empire, now: i64) -> Vec<&'a News> {
    let since = empire.last_news;
    empire.last_news = now;
    let mut items: Vec<&News> = news.iter().filter(|n| n.time > since).collect();
    items.sort_by_key(|n| (n.day, n.time));
    items
}

fn name_of(empires: &[Empire], slot: Option<usize>) -> Option<String> {
    let slot = slot?;
    empires
        .iter()
        .find(|e| e.number == slot)
        .map(|e| e.name.clone())
}

/// The day's newspaper (`5680:0160`), written at the start of the day:
/// its masthead and what its editors make up. The newspaper changes hands
/// now and then.
pub fn daily_paper(galaxy: &mut Galaxy, empires: &[Empire], rng: &mut Rng) -> Vec<NewsKind> {
    let mut items = vec![NewsKind::Masthead(galaxy.newspaper)];
    match galaxy.newspaper {
        Paper::FarmerBob => {
            if rng.rnd(3) == 0 {
                let n = rng.rnd(3) as u8;
                items.push(NewsKind::Crops(n));
            }
            if rng.rnd(7) == 0 {
                match rng.rnd(4) {
                    1 => items.push(NewsKind::Tollway(rng.rnd(999))),
                    n => items.push(NewsKind::Farm(n as u8)),
                }
            }
            if rng.rnd(10) == 0 {
                galaxy.newspaper = Paper::Rahad;
                items.push(NewsKind::RahadReturns);
            }
        }
        Paper::Rahad => {
            if rng.rnd(5) == 0 {
                match rng.rnd(3) {
                    1 => {
                        // The letter is drawn before the number.
                        let letter = char::from(b'A' + rng.rnd(26) as u8);
                        let number = rng.rnd(9999) + 1;
                        items.push(NewsKind::ScienceStation { number, letter });
                    }
                    n => items.push(NewsKind::Military(n as u8)),
                }
            }
            if rng.rnd(5) == 0 {
                match rng.rnd(4) {
                    0 => {
                        if let Some(name) = name_of(empires, galaxy.planet_master) {
                            items.push(NewsKind::MilitaryTarget(name));
                        }
                    }
                    1 => {
                        if let Some(name) = name_of(empires, galaxy.weapons_master) {
                            items.push(NewsKind::StrongOpponent(name));
                        }
                    }
                    2 => {
                        if let Some(name) = name_of(empires, galaxy.solar_master) {
                            items.push(NewsKind::UnitedOffense(name));
                        }
                    }
                    _ => items.push(NewsKind::AllQuiet),
                }
            }
            if rng.rnd(10) == 0 {
                galaxy.newspaper = Paper::GalacticStar;
                items.push(NewsKind::RahadRetiring);
            }
        }
        Paper::GalacticStar => {
            if rng.rnd(10) == 0 {
                if rng.rnd(3) == 0 {
                    items.push(NewsKind::Reko(0));
                } else if rng.rnd(3) == 0 {
                    items.push(NewsKind::Reko(1));
                } else if rng.rnd(3) == 0 {
                    items.push(NewsKind::Reko(2));
                } else if rng.rnd(10) == 0 {
                    items.push(NewsKind::Perot);
                }
            }
            if rng.rnd(10) == 0 {
                if rng.rnd(3) == 0 {
                    items.push(NewsKind::Galaxy(0));
                } else if rng.rnd(3) == 0 {
                    items.push(NewsKind::Galaxy(1));
                } else if rng.rnd(3) == 0 {
                    items.push(NewsKind::Galaxy(2));
                } else if rng.rnd(10) == 0 {
                    items.push(NewsKind::Galaxy(3));
                }
            }
            if rng.rnd(10) == 0 {
                galaxy.newspaper = Paper::FarmerBob;
                items.push(NewsKind::StarBankrupt);
            }
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 44, 1_000)
    }

    #[test]
    fn ten_days_are_kept() {
        let mut g = galaxy();
        let mut news = Vec::new();
        report(&mut news, &g, 10, NewsKind::GameReset);
        for _ in 0..9 {
            new_day(&mut g, &mut news);
        }
        assert_eq!(day(&news, &g, 9).map(|d| d.len()), Some(1));
        assert!(day(&news, &g, 0).is_none(), "nothing today");
        new_day(&mut g, &mut news);
        assert!(news.is_empty());
    }

    #[test]
    fn new_news_since_the_last_reading() {
        let mut g = galaxy();
        let mut empire = Empire::new(0, &GalaxySettings::default(), 0);
        let mut news = Vec::new();
        report(&mut news, &g, 10, NewsKind::AllQuiet);
        new_day(&mut g, &mut news);
        report(&mut news, &g, 20, NewsKind::Perot);
        assert_eq!(new_since(&news, &mut empire, 30).len(), 2);
        assert_eq!(empire.last_news, 30);
        assert!(new_since(&news, &mut empire, 40).is_empty());
    }

    #[test]
    fn the_newspapers_change_hands() {
        let mut g = galaxy();
        let mut seen = std::collections::HashSet::new();
        let mut rng = Rng::new(7, 7);
        for _ in 0..500 {
            let items = daily_paper(&mut g, &[], &mut rng);
            assert!(matches!(items[0], NewsKind::Masthead(_)));
            seen.insert(g.newspaper);
            for item in &items {
                if let NewsKind::ScienceStation { number, letter } = item {
                    assert!((1..=9999).contains(number) && letter.is_ascii_uppercase());
                }
            }
        }
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn the_verbs_follow_the_score() {
        assert_eq!(
            InvasionVerb::from_score(11, false),
            InvasionVerb::Pulverized
        );
        assert_eq!(InvasionVerb::from_score(5, false), InvasionVerb::Demolished);
        assert_eq!(
            InvasionVerb::from_score(2, true),
            InvasionVerb::CompletelyDestroyed
        );
        assert_eq!(
            InvasionVerb::from_score(0, true),
            InvasionVerb::UnsuccessfullyAttacked
        );
    }
}
