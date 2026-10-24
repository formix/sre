//! One player at a time per galaxy (`docs/DESIGN.md`, "Concurrency"), like
//! the original's `INUSE.SR`: an exclusive `flock` on `<slug>.lock`. The
//! file records who holds the lock and since when, so a second player can
//! be told ("X is playing G since 21:40").

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// Who holds a galaxy's lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub login: String,
    /// Seconds since the epoch.
    pub since: i64,
}

/// Held while the galaxy is played; released when dropped (or when the
/// process ends, however it ends).
#[derive(Debug)]
pub struct GalaxyLock {
    file: File,
}

fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        // Group-writable: every player of the shared directory uses it.
        .mode(0o664)
        .open(path)
}

impl GalaxyLock {
    /// Takes the lock if it is free; otherwise returns who holds it (`None`
    /// when the holder has not written its name yet).
    pub fn try_acquire(
        path: &Path,
        login: &str,
        now: i64,
    ) -> io::Result<Result<GalaxyLock, Option<Holder>>> {
        let file = open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Ok(GalaxyLock::claim(file, login, now)?)),
            Err(TryLockError::WouldBlock) => Ok(Err(read_holder(path)?)),
            Err(TryLockError::Error(e)) => Err(e),
        }
    }

    /// Waits until the lock is free, then takes it. `now` is called once
    /// the lock is held, for the time recorded.
    pub fn acquire(path: &Path, login: &str, now: impl FnOnce() -> i64) -> io::Result<GalaxyLock> {
        let file = open(path)?;
        file.lock()?;
        GalaxyLock::claim(file, login, now())
    }

    fn claim(mut file: File, login: &str, now: i64) -> io::Result<GalaxyLock> {
        file.set_len(0)?;
        file.seek(SeekFrom::Start(0))?;
        writeln!(file, "{login}\n{now}")?;
        file.flush()?;
        Ok(GalaxyLock { file })
    }
}

impl Drop for GalaxyLock {
    fn drop(&mut self) {
        // The holder's record is left in the file; only the lock tells
        // whether it is current.
        let _ = self.file.unlock();
    }
}

/// The holder recorded in a lock file (the last one, if nobody holds it
/// now).
pub fn read_holder(path: &Path) -> io::Result<Option<Holder>> {
    let mut text = String::new();
    match File::open(path) {
        Ok(mut file) => {
            file.read_to_string(&mut text)?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let mut lines = text.lines();
    let (Some(login), Some(since)) = (lines.next(), lines.next()) else {
        return Ok(None);
    };
    Ok(since.trim().parse().ok().map(|since| Holder {
        login: login.to_string(),
        since,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_player_is_told_who_plays() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("andromeda.lock");
        let first = GalaxyLock::try_acquire(&path, "alice", 1000)
            .unwrap()
            .unwrap();
        let busy = GalaxyLock::try_acquire(&path, "bob", 1001).unwrap();
        assert_eq!(
            busy.unwrap_err(),
            Some(Holder {
                login: "alice".into(),
                since: 1000
            })
        );
        drop(first);
        let second = GalaxyLock::try_acquire(&path, "bob", 1002).unwrap();
        assert!(second.is_ok());
        assert_eq!(
            read_holder(&path).unwrap(),
            Some(Holder {
                login: "bob".into(),
                since: 1002
            })
        );
    }

    #[test]
    fn a_waiting_player_gets_the_lock_when_it_is_released() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("g.lock");
        let first = GalaxyLock::try_acquire(&path, "alice", 1).unwrap().unwrap();
        let waiting = {
            let path = path.clone();
            std::thread::spawn(move || GalaxyLock::acquire(&path, "bob", || 2).map(|_| ()))
        };
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(!waiting.is_finished());
        drop(first);
        waiting.join().unwrap().unwrap();
        assert_eq!(read_holder(&path).unwrap().unwrap().login, "bob");
    }

    #[test]
    fn no_file_no_holder() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(read_holder(&tmp.path().join("none.lock")).unwrap(), None);
    }
}
