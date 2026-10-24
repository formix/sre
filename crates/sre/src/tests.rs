//! Whole sessions, driven through a scripted terminal on a temporary data
//! directory.

use std::collections::BTreeSet;
use std::path::Path;

use sre_core::empire::TurnStep;
use sre_store::{DataDir, GalaxyDb, GalaxyLock, GalaxyState};
use sre_ui::Console;
use sre_ui::terminal::ScriptedTerm;

use crate::error::AppError;
use crate::session::Session;
use crate::{lock, reset};

const START: i64 = 1_800_000_000;
const DAY: i64 = 86_400;

/// Enter for every reset question: the defaults.
const DEFAULT_RESET: &str = "\n\n\n\n\n\n\n\n\n\n";
/// Name the empire and confirm.
const CREATE: &str = "Gregorious\n\n";
/// Play, pay automatically, buy the food short (the market suggests the
/// shortfall), leave the market, feed the people (no army yet), leave
/// Government Spending. Then "Continue?" is asked.
const ONE_TURN: &str = "4\nB\nC\nQ";

struct Galaxy {
    _tmp: tempfile::TempDir,
    dir: DataDir,
}

fn galaxy(seed: u64) -> Galaxy {
    let tmp = tempfile::tempdir().unwrap();
    let dir = DataDir::new(tmp.path());
    let mut term = ScriptedTerm::new(DEFAULT_RESET);
    reset::reset(
        &mut Console::new(&mut term),
        &dir,
        Some("Andromeda".into()),
        Some(seed),
        "root",
        START,
    )
    .unwrap();
    assert!(term.plain_output().contains("The game was reset."));
    Galaxy { _tmp: tmp, dir }
}

/// A session as `login` at `now` with these keys; its result and output.
fn session(g: &Galaxy, login: &str, now: i64, keys: &str) -> (Result<(), AppError>, String) {
    let mut term = ScriptedTerm::new(keys);
    let db = GalaxyDb::open(&g.dir.database("andromeda")).unwrap();
    let result = Session::new(Console::new(&mut term), db, login.into(), now)
        .and_then(|mut session| session.run());
    (result, term.plain_output())
}

fn state(g: &Galaxy) -> GalaxyState {
    GalaxyDb::open(&g.dir.database("andromeda"))
        .unwrap()
        .load()
        .unwrap()
}

#[test]
fn a_new_player_creates_an_empire_and_plays_a_turn() {
    let g = galaxy(42);
    let keys = format!("{CREATE}{ONE_TURN}nQ");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("You now rule Gregorious."), "{out}");
    assert!(out.contains("You receive 33 credits from the Galactic Coordinator!"));
    assert!(out.contains("Empire Status"));
    assert!(out.contains("credits in taxes"));
    assert!(out.contains("A net population change of"));
    assert!(out.contains("List of Players/Scores:"));

    let state = state(&g);
    let empire = state.empire_of("alice").unwrap();
    assert_eq!(empire.name, "Gregorious");
    assert_eq!((empire.turn, empire.turns_used), (-19, 1));
    assert_eq!(empire.turn_step, TurnStep::None);
    assert!(empire.population > 40);
    // 53 grown, 40 × 38 / 100 = 15 eaten.
    assert_eq!(empire.food, 53 - 15);
    assert_eq!(
        state.galaxy.coordinator_treasury,
        10_000 - 33 + empire.taxable_income * 15 / 1000
    );
}

#[test]
fn a_broken_off_turn_resumes_where_it_stopped() {
    let g = galaxy(7);
    // The input ends at the bill: as a Ctrl+C after production.
    let (result, _) = session(&g, "alice", START + 10, &format!("{CREATE}4"));
    assert!(matches!(result, Err(AppError::Quit)), "{result:?}");
    let before = state(&g).empire_of("alice").unwrap().clone();
    assert_eq!(before.turn_step, TurnStep::Produced);
    assert_eq!(before.turns_used, 0);

    let (result, out) = session(&g, "alice", START + 20, &format!("{ONE_TURN}nQ"));
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("Continuing previously interrupted turn..."),
        "{out}"
    );
    // No second production and no second allowance.
    assert!(!out.contains("credits in taxes"), "{out}");
    assert!(!out.contains("Galactic Coordinator!"), "{out}");
    let after = state(&g).empire_of("alice").unwrap().clone();
    assert_eq!(
        (after.turn, after.turns_used, after.turn_step),
        (-19, 1, TurnStep::None)
    );
    assert!(after.money < before.money, "the bill was paid");
}

#[test]
fn the_same_seed_and_keys_replay_the_same_game() {
    let play = |seed| {
        let g = galaxy(seed);
        let keys = format!("{CREATE}{ONE_TURN}\n{}nQ", &ONE_TURN[1..]);
        let (result, _) = session(&g, "alice", START + 10, &keys);
        assert!(result.is_ok());
        let state = state(&g);
        assert_eq!(state.empires[0].turns_used, 2);
        state
    };
    assert_eq!(play(99), play(99));
    assert_ne!(play(99).rng, play(100).rng);
}

#[test]
fn a_new_day_brings_new_turns() {
    let g = galaxy(5);
    let five_turns = format!(
        "{CREATE}{ONE_TURN}{}",
        format!("\n{}", &ONE_TURN[1..]).repeat(4)
    );
    let (result, out) = session(&g, "alice", START + 10, &format!("{five_turns}Q"));
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert_eq!(state(&g).empires[0].turns_used, 5);

    let (_, out) = session(&g, "alice", START + 20, "4Q");
    assert!(
        out.contains("You have used all of your turns for today."),
        "{out}"
    );

    let (_, out) = session(&g, "alice", START + DAY, "Q");
    assert!(out.contains("Running daily maintenance..."), "{out}");
    assert_eq!(state(&g).empires[0].turns_used, 0);
}

#[test]
fn a_second_player_gets_another_slot_and_a_unique_name() {
    let g = galaxy(3);
    let (result, _) = session(&g, "alice", START + 10, &format!("{CREATE}Q"));
    assert!(result.is_ok());
    let keys = "gregorious\nBo\n!!!\nSecond\n\nQ";
    let (result, out) = session(&g, "bob", START + 20, keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("already being used by empire Gregorious"),
        "{out}"
    );
    assert!(out.contains("Please use a longer name."), "{out}");
    assert!(
        out.contains("Please use a name rather than symbols."),
        "{out}"
    );
    let state = state(&g);
    assert_eq!(state.empire_of("bob").unwrap().name, "Second");
    assert_eq!(state.empire_of("bob").unwrap().number, 1);
}

#[test]
fn a_busy_galaxy_tells_who_plays() {
    let g = galaxy(1);
    let _held = GalaxyLock::try_acquire(&g.dir.lock_file("andromeda"), "alice", START)
        .unwrap()
        .unwrap();
    let mut term = ScriptedTerm::new("n");
    let result = lock::acquire(
        &mut Console::new(&mut term),
        &g.dir,
        "andromeda",
        "Andromeda",
        "bob",
        START + 5,
    );
    assert!(matches!(result, Err(AppError::Stopped)));
    let out = term.plain_output();
    assert!(out.contains("alice is playing Andromeda since "), "{out}");
    assert!(out.contains("Do you want to wait?"), "{out}");
}

#[test]
fn reset_keeps_an_existing_galaxy_unless_confirmed() {
    let g = galaxy(1);
    session(&g, "alice", START + 10, &format!("{CREATE}Q"))
        .0
        .unwrap();
    let mut term = ScriptedTerm::new("\n");
    reset::reset(
        &mut Console::new(&mut term),
        &g.dir,
        Some("Andromeda".into()),
        None,
        "root",
        START + 50,
    )
    .unwrap();
    assert!(term.plain_output().contains("already exists"));
    assert_eq!(state(&g).empires.len(), 1, "kept");

    let mut term = ScriptedTerm::new(&format!("y{DEFAULT_RESET}"));
    reset::reset(
        &mut Console::new(&mut term),
        &g.dir,
        Some("Andromeda".into()),
        None,
        "root",
        START + 60,
    )
    .unwrap();
    assert!(state(&g).empires.is_empty(), "wiped");
}

/// Message ids used as `t!("id"` in the program's sources.
fn used_messages() -> BTreeSet<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut used = BTreeSet::new();
    for krate in ["sre", "sre-ui"] {
        for entry in std::fs::read_dir(crates.join(krate).join("src")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "rs") || path.ends_with("tests.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            // Skip the test modules: they print made-up texts.
            let source = source
                .split("#[cfg(test)]\nmod tests {")
                .next()
                .unwrap_or_default();
            for piece in source.split("t!(").skip(1) {
                let piece = piece.trim_start();
                if let Some(rest) = piece.strip_prefix('"')
                    && let Some(end) = rest.find('"')
                {
                    used.insert(rest[..end].to_string());
                }
            }
        }
    }
    used
}

/// The program uses every message of the English catalogs (the compiler
/// already checks the other way: every `t!` id exists).
#[test]
fn every_message_is_used() {
    let used = used_messages();
    let locale = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/locale");
    for set in ["original", "rewritten"] {
        let source = std::fs::read_to_string(locale.join(set).join("en/sre.ftl")).unwrap();
        let unused: Vec<&str> = source
            .lines()
            .filter_map(|line| line.split_once(" =").map(|(id, _)| id))
            .filter(|id| !id.starts_with(['#', ' ']) && !id.is_empty())
            .filter(|id| !used.contains(*id))
            .collect();
        assert!(unused.is_empty(), "{set}: unused messages {unused:?}");
    }
}
