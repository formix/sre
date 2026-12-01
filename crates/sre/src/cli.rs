//! The command line (`docs/DESIGN.md`, "Galaxies", "Admin").

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `sre [GALAXY]`: play the galaxy named, the only one, or a chosen one.
    Play {
        galaxy: Option<String>,
    },
    /// `sre reset [GALAXY] [--seed N]`: create or wipe a galaxy.
    Reset {
        galaxy: Option<String>,
        seed: Option<u64>,
    },
    /// `sre maint [GALAXY]`: run the maintenance due (all galaxies by
    /// default), e.g. from cron.
    Maint {
        galaxy: Option<String>,
    },
    Help,
    Version,
}

pub const USAGE: &str = "\
Usage: sre [GALAXY]                   play (the only galaxy, or choose one)
       sre reset [GALAXY] [--seed N]   create or wipe a galaxy (administrators)
       sre maint [GALAXY]              run the maintenance due (all galaxies), e.g. from cron
       sre --version | --help
Galaxies live in $SRE_DATA_DIR (default /var/games/sre).
";

/// The release name, in the original's style: Cargo's `0.994.3` is
/// "0.994c", the third release after the original's 0.994b (the patch
/// number is the letter; the git tag is `v0.994c`).
pub fn release() -> String {
    release_name(env!("CARGO_PKG_VERSION"))
}

fn release_name(version: &str) -> String {
    let mut parts = version.splitn(3, '.');
    let (Some(major), Some(minor), Some(patch)) = (parts.next(), parts.next(), parts.next()) else {
        return version.to_string();
    };
    match patch.parse::<u8>() {
        Ok(n @ 1..=26) => format!("{major}.{minor}{}", char::from(b'a' + n - 1)),
        _ => version.to_string(),
    }
}

/// Parses the arguments after the program name.
pub fn parse(args: &[String]) -> Result<Command, String> {
    let mut args = args.iter().map(String::as_str).peekable();
    let reset = args.peek() == Some(&"reset");
    let maint = args.peek() == Some(&"maint");
    if reset || maint {
        args.next();
    }
    let mut galaxy = None;
    let mut seed = None;
    while let Some(arg) = args.next() {
        match arg {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--seed" if reset => {
                let value = args.next().ok_or("--seed needs a number")?;
                seed = Some(
                    value
                        .parse()
                        .map_err(|_| format!("--seed: not a number: {value}"))?,
                );
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
            _ if galaxy.is_none() => galaxy = Some(arg.to_string()),
            _ => return Err(format!("unexpected argument {arg}")),
        }
    }
    Ok(if reset {
        Command::Reset { galaxy, seed }
    } else if maint {
        Command::Maint { galaxy }
    } else {
        Command::Play { galaxy }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn play_and_reset() {
        assert_eq!(parse(&args(&[])), Ok(Command::Play { galaxy: None }));
        assert_eq!(
            parse(&args(&["Andromeda"])),
            Ok(Command::Play {
                galaxy: Some("Andromeda".into())
            })
        );
        assert_eq!(
            parse(&args(&["reset", "--seed", "42", "Sombrero"])),
            Ok(Command::Reset {
                galaxy: Some("Sombrero".into()),
                seed: Some(42)
            })
        );
        assert_eq!(parse(&args(&["reset", "-h"])), Ok(Command::Help));
        assert_eq!(
            parse(&args(&["maint"])),
            Ok(Command::Maint { galaxy: None })
        );
        assert_eq!(
            parse(&args(&["maint", "Sombrero"])),
            Ok(Command::Maint {
                galaxy: Some("Sombrero".into())
            })
        );
        assert!(parse(&args(&["maint", "--seed", "1"])).is_err());
        assert_eq!(parse(&args(&["--version"])), Ok(Command::Version));
    }

    #[test]
    fn release_names() {
        assert_eq!(release_name("0.994.3"), "0.994c");
        assert_eq!(release_name("0.994.1"), "0.994a");
        assert_eq!(release_name("1.0.26"), "1.0z");
        assert_eq!(release_name("0.994.0"), "0.994.0");
        assert_eq!(release_name("0.994.3-rc1"), "0.994.3-rc1");
        assert_eq!(release(), "0.994c");
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(parse(&args(&["--seed", "1"])).is_err());
        assert!(parse(&args(&["reset", "--seed"])).is_err());
        assert!(parse(&args(&["reset", "--seed", "x"])).is_err());
        assert!(parse(&args(&["a", "b"])).is_err());
        assert!(parse(&args(&["--frobnicate"])).is_err());
    }
}
