//! `sre reset [GALAXY] [--seed N]`: creates or wipes a galaxy, asking the
//! original's reset questions (`6923:0128`).

use sre_core::galaxy::{Galaxy, GalaxySettings};
use sre_core::rng::Rng;
use sre_store::paths::slug;
use sre_store::{DataDir, GalaxyDb};
use sre_ui::i18n::name;
use sre_ui::{Console, Term, t};

use crate::error::{AppError, Result};
use crate::lock;

/// Names offered when none is given (`data/galaxy-names.txt`).
const GALAXY_NAMES: &str = include_str!("../../../data/galaxy-names.txt");

/// The RNG stream of every galaxy; the seed alone tells galaxies apart.
const RNG_STREAM: u64 = 0;

/// The first name of the list whose galaxy does not exist yet.
pub fn unused_name(existing: &[String]) -> String {
    GALAXY_NAMES
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .find(|candidate| !existing.contains(&slug(candidate)))
        .map(str::to_string)
        .unwrap_or_else(|| format!("Galaxy {}", existing.len() + 1))
}

/// The answers to the reset questions.
struct Answers {
    settings: GalaxySettings,
    planets_market: i32,
    food_market: i32,
}

// RE-CHECK(field): the ranges and defaults: 6923:0128 pushes three values
// per question (min, max, default assumed); galaxy.md gives 15..100 for
// the tax rate and 100..25000 for the planets [orig 6923:0128]
fn ask_questions<T: Term>(console: &mut Console<T>) -> Result<Answers> {
    let defaults = GalaxySettings::default();
    let inflation = console.ask_yes_no(&t!("reset-inflation"), defaults.inflation)?;
    let mut ask = |text: String, min: i64, max: i64, default: i64| {
        console.ask_number(&text, min, max, default)
    };
    let days = ask(t!("reset-days"), 1, 14, defaults.days_per_interval.into())?;
    let turns = ask(t!("reset-turns"), 1, 12, defaults.turns_per_interval.into())?;
    let protection = ask(
        t!("reset-protection"),
        0,
        30,
        defaults.protection_turns.into(),
    )?;
    let tax = ask(t!("reset-tax"), 15, 100, defaults.galactic_tax_rate.into())?;
    let planets = ask(t!("reset-planets"), 100, 25_000, 100)?;
    let limit = ask(
        t!("reset-planet-limit"),
        -1,
        25_000,
        defaults.planets_per_turn.into(),
    )?;
    let regeneration = ask(
        t!("reset-regeneration"),
        0,
        32_000,
        defaults.regeneration_seconds.into(),
    )?;
    let food = ask(t!("reset-food"), 0, 1_000, 70)?;
    Ok(Answers {
        settings: GalaxySettings {
            inflation,
            days_per_interval: days as i16,
            turns_per_interval: turns as i16,
            protection_turns: protection as i16,
            galactic_tax_rate: tax as i16,
            planets_per_turn: limit as i32,
            regeneration_seconds: regeneration as i16,
        },
        planets_market: planets as i32,
        food_market: food as i32 * 1000,
    })
}

pub fn reset<T: Term>(
    console: &mut Console<T>,
    dir: &DataDir,
    named: Option<String>,
    seed: Option<u64>,
    login: &str,
    now: i64,
) -> Result<()> {
    let galaxy_name = match named {
        Some(named) => named.trim().to_string(),
        None => unused_name(&dir.list()?),
    };
    let id = slug(&galaxy_name);
    if id.is_empty() {
        console.line(&t!("reset-bad-name"));
        return Err(AppError::Stopped);
    }
    std::fs::create_dir_all(dir.galaxies())?;
    let _lock = lock::acquire(console, dir, &id, &galaxy_name, login, now)?;

    console.title(&t!("reset-title"));
    console.line(&t!("reset-galaxy", galaxy = name(&galaxy_name)));
    let path = dir.database(&id);
    if path.exists()
        && !console.ask_yes_no(&t!("reset-exists", galaxy = name(&galaxy_name)), false)?
    {
        return Ok(());
    }
    let answers = ask_questions(console)?;
    let galaxy = Galaxy::new(
        galaxy_name,
        answers.settings,
        answers.food_market,
        answers.planets_market,
        now,
    );
    let rng = Rng::new(seed.unwrap_or(now as u64), RNG_STREAM);

    // The new galaxy is written completely before it replaces the old one.
    let fresh = path.with_extension("db.new");
    if fresh.exists() {
        std::fs::remove_file(&fresh)?;
    }
    let created = GalaxyDb::create(&fresh, &galaxy, rng.state()).and_then(|mut db| {
        // "The game was reset." opens the news (`6923:03ee`).
        let mut news = Vec::new();
        sre_core::news::report(&mut news, &galaxy, now, sre_core::news::NewsKind::GameReset);
        db.save_with(
            &galaxy,
            &[],
            Some(sre_store::Shared {
                bonds: &[],
                notices: &[],
                deals: &[],
                missions: &[],
                pirates: &[],
                messages: &[],
                news: &news,
            }),
            rng.state(),
        )
    });
    match created {
        Ok(()) => {}
        Err(e) => {
            let _ = std::fs::remove_file(&fresh);
            return Err(e.into());
        }
    }
    std::fs::rename(&fresh, &path)?;
    console.line(&t!("reset-done"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_the_first_unused_name() {
        assert_eq!(unused_name(&[]), "Andromeda");
        let second = unused_name(&["andromeda".to_string()]);
        assert_ne!(second, "Andromeda");
        assert!(!second.is_empty());
    }
}
