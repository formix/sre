//! Taking a galaxy's lock, telling the player who holds it and offering to
//! wait (`docs/DESIGN.md`, "Concurrency").

use sre_store::{DataDir, GalaxyLock};
use sre_ui::i18n::name;
use sre_ui::{Console, Term, t};

use crate::error::{AppError, Result};
use crate::system;

pub fn acquire<T: Term>(
    console: &mut Console<T>,
    dir: &DataDir,
    slug: &str,
    galaxy_name: &str,
    login: &str,
    now: i64,
) -> Result<GalaxyLock> {
    let path = dir.lock_file(slug);
    let holder = match GalaxyLock::try_acquire(&path, login, now)? {
        Ok(lock) => return Ok(lock),
        Err(holder) => holder,
    };
    let (player, since) = match holder {
        Some(holder) => (holder.login, system::clock_time(holder.since)),
        None => ("?".to_string(), "?".to_string()),
    };
    console.line(&t!(
        "lock-busy",
        player = name(&player),
        galaxy = name(galaxy_name),
        since = since
    ));
    if !console.ask_yes_no(&t!("lock-wait"), true)? {
        return Err(AppError::Stopped);
    }
    console.line(&t!("lock-waiting"));
    // The terminal's own mode while waiting, so that Ctrl+C interrupts.
    console.term().suspend_raw_mode();
    let lock = GalaxyLock::acquire(&path, login, system::now);
    console.term().resume_raw_mode();
    Ok(lock?)
}
