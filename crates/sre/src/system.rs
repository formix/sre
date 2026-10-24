//! What the program asks of the system: who plays, the clock, and the
//! rights on the data directory (`docs/DESIGN.md`, "Player identity",
//! "Shared data").

use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use nix::sys::stat::{Mode, umask};
use nix::unistd::{Uid, User, getuid};
use sre_store::DataDir;

/// The player: the login name of the user running the program, from the
/// password database (not `$USER`, which anyone can set).
pub fn login() -> io::Result<String> {
    User::from_uid(getuid())
        .map_err(io::Error::from)?
        .map(|user| user.name)
        .ok_or_else(|| io::Error::other("the current user has no login name"))
}

/// Seconds since the epoch, 64-bit (no 2038 limit).
pub fn now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    }
}

/// "21:40", the local time of a time stamp.
pub fn clock_time(seconds: i64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(seconds, 0) {
        chrono::LocalResult::Single(time) | chrono::LocalResult::Ambiguous(time, _) => {
            time.format("%H:%M").to_string()
        }
        chrono::LocalResult::None => "?".to_string(),
    }
}

/// "2026-10-24 21:40", the local date and time of a time stamp.
pub fn clock_date(seconds: i64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(seconds, 0) {
        chrono::LocalResult::Single(time) | chrono::LocalResult::Ambiguous(time, _) => {
            time.format("%Y-%m-%d %H:%M").to_string()
        }
        chrono::LocalResult::None => "?".to_string(),
    }
}

/// Files the program creates stay writable by the group: in the shared
/// directory, every player writes the galaxies (group `games`).
pub fn share_new_files() {
    umask(Mode::from_bits_truncate(0o002));
}

/// Only root may reset galaxies in the shared directory; in a private
/// directory (`SRE_DATA_DIR`), its owner may (decision of 2026-10-21).
pub fn may_reset(dir: &DataDir) -> bool {
    let uid = getuid();
    if uid.is_root() {
        return true;
    }
    if dir.is_shared() {
        return false;
    }
    match nix::sys::stat::stat(dir.root()) {
        Ok(info) => Uid::from_raw(info.st_uid) == uid,
        // A directory not created yet will be the user's own.
        Err(nix::errno::Errno::ENOENT) => true,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owner_may_reset_a_private_directory() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(may_reset(&DataDir::new(tmp.path())));
        assert!(may_reset(&DataDir::new(tmp.path().join("not-yet"))));
        if !getuid().is_root() {
            assert!(!may_reset(&DataDir::new(
                sre_store::paths::DEFAULT_DATA_DIR
            )));
            assert!(!may_reset(&DataDir::new("/")));
        }
    }

    #[test]
    fn times() {
        assert!(now() > 1_700_000_000);
        assert_eq!(clock_time(now()).len(), 5);
        assert!(!login().unwrap().is_empty());
    }
}
