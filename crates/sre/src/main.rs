//! Solar Realms Elite for Linux (`docs/DESIGN.md`).

mod attacks;
mod bank;
mod cli;
mod covert;
mod diplomacy;
mod error;
mod events;
mod lock;
mod messages;
mod news;
mod pirates;
mod reset;
mod screens;
mod session;
mod spending;
mod system;
#[cfg(test)]
mod tests;
mod trading;

use std::process::ExitCode;

use sre_store::paths::slug;
use sre_store::{DataDir, GalaxyDb};
use sre_ui::format::color;
use sre_ui::i18n::{self, name};
use sre_ui::{Console, Term, Terminal, t};

use crate::cli::Command;
use crate::error::{AppError, Result};
use crate::session::Session;

/// The galaxy to play: the one named, the only one, or the player's choice.
fn choose_galaxy<T: Term>(
    console: &mut Console<T>,
    dir: &DataDir,
    named: Option<String>,
) -> Result<Option<String>> {
    if let Some(named) = named {
        let id = slug(&named);
        if id.is_empty() || !dir.database(&id).exists() {
            console.line(&t!("choose-unknown", galaxy = name(&named)));
            return Ok(None);
        }
        return Ok(Some(id));
    }
    let galaxies = dir.list()?;
    match galaxies.len() {
        0 => {
            console.line(&t!("choose-none"));
            Ok(None)
        }
        1 => Ok(galaxies.into_iter().next()),
        count => {
            console.title(&t!("choose-title"));
            for (i, galaxy) in galaxies.iter().enumerate() {
                let key = i + 1;
                console.line(&t!("choose-entry", key = key, galaxy = name(galaxy)));
            }
            let picked = console.ask_amount(&t!("choose-prompt"), 1, count as i64)?;
            Ok((picked >= 1).then(|| galaxies[picked as usize - 1].clone()))
        }
    }
}

fn play<T: Term>(console: &mut Console<T>, dir: &DataDir, named: Option<String>) -> Result<()> {
    let Some(id) = choose_galaxy(console, dir, named)? else {
        return Ok(());
    };
    let login = system::login()?;
    let _lock = lock::acquire(console, dir, &id, &id, &login, system::now())?;
    let db = GalaxyDb::open(&dir.database(&id))?;
    // The clock is read once the galaxy is ours (the wait may be long).
    let mut session = Session::new(Console::new(console.term()), db, login, system::now())?;
    session.backup = Some(dir.backup(&id));
    session.run()
}

/// `sre maint [GALAXY]`: the maintenance of each galaxy (or the one
/// named), without playing. A galaxy in play is skipped: its player's
/// session runs the maintenance, and the next `sre maint` catches up.
fn maint<T: Term>(console: &mut Console<T>, dir: &DataDir, named: Option<String>) -> Result<()> {
    let slugs = match named {
        Some(named) => {
            let id = slug(&named);
            if id.is_empty() || !dir.database(&id).exists() {
                console.line(&t!("choose-unknown", galaxy = name(&named)));
                return Err(AppError::Stopped);
            }
            vec![id]
        }
        None => dir.list()?,
    };
    let login = system::login()?;
    for id in slugs {
        let now = system::now();
        let _lock = match sre_store::GalaxyLock::try_acquire(&dir.lock_file(&id), &login, now)? {
            Ok(lock) => lock,
            Err(holder) => {
                let (player, since) = holder.map_or(("?".into(), "?".into()), |h| {
                    (h.login, system::clock_time(h.since))
                });
                console.line(&t!(
                    "lock-busy",
                    player = name(&player),
                    galaxy = name(&id),
                    since = since
                ));
                console.line(&t!("maint-later"));
                continue;
            }
        };
        let db = GalaxyDb::open(&dir.database(&id))?;
        let mut session = Session::new(Console::new(console.term()), db, String::new(), now)?;
        session.backup = Some(dir.backup(&id));
        session.maintenance()?;
    }
    Ok(())
}

fn run(command: Command) -> Result<()> {
    let dir = DataDir::from_env();
    let mut terminal = Terminal::new();
    let mut console = Console::new(&mut terminal);
    let result = match command {
        Command::Reset { galaxy, seed } => {
            if system::may_reset(&dir) {
                let login = system::login()?;
                reset::reset(&mut console, &dir, galaxy, seed, &login, system::now())
            } else {
                console.line(&t!("reset-not-allowed"));
                Err(AppError::Stopped)
            }
        }
        Command::Play { galaxy } => play(&mut console, &dir, galaxy),
        Command::Maint { galaxy } => maint(&mut console, &dir, galaxy),
        Command::Help | Command::Version => Ok(()),
    };
    console.write(color::RESET);
    if matches!(result, Err(AppError::Quit)) {
        console.newline();
    }
    result
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match cli::parse(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("sre: {message}\n\n{}", cli::USAGE);
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Help => {
            print!("{}", cli::USAGE);
            return ExitCode::SUCCESS;
        }
        Command::Version => {
            println!(
                "sre {} (text set: {})",
                env!("CARGO_PKG_VERSION"),
                i18n::TEXT_SET
            );
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    i18n::init();
    system::share_new_files();
    match run(command) {
        Ok(()) | Err(AppError::Quit) => ExitCode::SUCCESS,
        Err(AppError::Stopped) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("sre: {e}");
            ExitCode::FAILURE
        }
    }
}
