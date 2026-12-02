//! Whole sessions, driven through a scripted terminal on a temporary data
//! directory.

use std::collections::BTreeSet;
use std::path::Path;

use sre_core::empire::TurnStep;
use sre_core::planets::PlanetType;
use sre_core::treaty::{PendingAction, Treaty, TreatyKind};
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
/// Play, decline lottery tickets (asked once a session), pay
/// automatically, buy the food short (the market suggests the shortfall),
/// leave the market, feed the people (no army yet), leave the bank,
/// Government Spending and the attack menu (no agents: no covert
/// operations menu). Then "Continue?" is asked.
const ONE_TURN: &str = "4\n\nB\nC\nQQQ";
/// A further turn of the same session, after "Continue? Yes".
const NEXT_TURN: &str = "\nB\nC\nQQQ";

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
    let result =
        Session::new(Console::new(&mut term), db, login.into(), now).and_then(|mut session| {
            session.backup = Some(g.dir.backup("andromeda"));
            session.run()
        });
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
    // Enter at the feeding question gives what the people need, and says so.
    assert!(
        out.contains("Your people require 15 megatons of food.\nHow much will you give? 15\n"),
        "{out}"
    );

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
fn a_new_empire_without_agents_skips_the_covert_operations() {
    // The original leaves the menu at once without agents (`409b:0a6d`):
    // a new empire goes from feeding its people straight to the bank.
    let g = galaxy(42);
    let keys = format!("{CREATE}{ONE_TURN}nQ");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert_eq!(state(&g).empire_of("alice").unwrap().agents, 0);
    assert!(!out.contains("Covert Operations"), "{out}");
    let galaxy_menu = out.find("Galaxy Menu").expect("the galaxy menu first");
    let status = out.find("Empire Status").expect("then the turn");
    assert!(galaxy_menu < status, "{out}");
}

#[test]
fn a_broken_off_turn_resumes_where_it_stopped() {
    let g = galaxy(7);
    // The input ends at the bill (after declining lottery tickets): as a
    // Ctrl+C after production.
    let (result, _) = session(&g, "alice", START + 10, &format!("{CREATE}4\n"));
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
        let keys = format!("{CREATE}{ONE_TURN}\n{}nQ", NEXT_TURN);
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
    let five_turns = format!("{CREATE}{ONE_TURN}{}", format!("\n{}", NEXT_TURN).repeat(4));
    let (result, out) = session(&g, "alice", START + 10, &format!("{five_turns}Q"));
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert_eq!(state(&g).empires[0].turns_used, 5);

    let (_, out) = session(&g, "alice", START + 20, "4\nQ");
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

/// The keys of a turn up to the bank (play, pay, buy food, feed; no
/// agents, so no covert operations menu).
const TO_BANK: &str = "4\n\nB\nC\n";
/// After the bank: leave Government Spending and the attack menu, don't
/// continue, quit.
const AFTER_BANK: &str = "QQnQ";

/// Changes the saved galaxy directly (to move a bond's maturity).
fn edit(g: &Galaxy, change: impl FnOnce(&mut GalaxyState)) {
    let mut db = GalaxyDb::open(&g.dir.database("andromeda")).unwrap();
    let mut state = db.load().unwrap();
    change(&mut state);
    let empires: Vec<&sre_core::empire::Empire> = state.empires.iter().collect();
    db.save_with(
        &state.galaxy,
        &empires,
        Some(sre_store::Shared {
            bonds: &state.bonds,
            notices: &state.notices,
            deals: &state.deals,
            missions: &state.missions,
            pirates: &state.pirates,
            messages: &state.messages,
            news: &state.news,
        }),
        state.rng,
    )
    .unwrap();
}

#[test]
fn deposits_withdrawals_and_loans() {
    let g = galaxy(11);
    let keys = format!("{CREATE}{TO_BANK}D5000\nW2000\nQ{AFTER_BANK}");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Welcome to First Intergalactic Bank of The Solar Realm"));
    assert!(out.contains("% daily interest rate,\nhow much do you wish to deposit?"));
    assert!(out.contains("and 5000 credits in the bank."), "{out}");
    assert_eq!(state(&g).empires[0].bank, 3_000);

    // Next turn: interest (3000 / 500 × 3 = 18), then everything withdrawn
    // and 1000 borrowed.
    let keys = format!("{TO_BANK}W3018\nL1000\nyQ{AFTER_BANK}");
    let (result, out) = session(&g, "alice", START + 20, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("That will require a 30 finance charge."),
        "{out}"
    );
    assert!(out.contains("The yearly payment is 43 credits."), "{out}");
    let empire = state(&g).empires[0].clone();
    assert_eq!((empire.bank, empire.loan_payment), (-1_030, 43));
}

#[test]
fn the_planet_types_show_how_many_are_owned() {
    let g = galaxy(13);
    // Leave the bank, Colonize planets (6), no planet type.
    let keys = format!("{CREATE}{TO_BANK}Q6Q{AFTER_BANK}");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Buy Planets"), "{out}");
    // A new empire's planets (Empire::new).
    for line in [
        "[P] Petroleum                  0",
        "[E] Education                  3",
        "[T] Tourism                    9",
        "[F] Food                       1",
        "[O] Ore                        9",
        "[U] Urban                      3",
        "[A] Antipollution              0",
    ] {
        assert!(out.contains(line), "{line:?}\n{out}");
    }
}

#[test]
fn several_planet_types_are_bought_in_one_visit() {
    let g = galaxy(14);
    let keys = format!("{CREATE}{ONE_TURN}nQ");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    edit(&g, |state| state.empires[0].money = 1_000_000);

    // Colonize planets (6): 2 ore, then 1 tourism, then no more types.
    let keys = format!("{TO_BANK}Q6O2\nT1\nQ{AFTER_BANK}");
    let (result, out) = session(&g, "alice", START + 20, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    let menus = out.matches("[P] Petroleum").count();
    assert_eq!(menus, 3, "{out}");
    assert!(out.contains("[O] Ore                       11"), "{out}");
    let maxes: Vec<&str> = out
        .match_indices("How many planets?  [MAX=")
        .map(|(i, m)| &out[i + m.len()..])
        .collect();
    let first: i32 = maxes[0].split(']').next().unwrap().parse().unwrap();
    let second: i32 = maxes[1].split(']').next().unwrap().parse().unwrap();
    assert_eq!(second, first - 2, "{out}");
    let state = state(&g);
    let empire = &state.empires[0];
    assert_eq!(empire.planets.count(PlanetType::Ore), 11);
    assert_eq!(empire.planets.count(PlanetType::Tourism), 10);
    assert_eq!(empire.turn_state.planets_bought, 3);
}

#[test]
fn treasury_bonds_are_paid_back() {
    let g = galaxy(12);
    let keys = format!("{CREATE}{TO_BANK}I12\nQ{AFTER_BANK}");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("which return 10,000 credits after 14 turns"),
        "{out}"
    );
    assert!(out.contains("(Sometime after year -6.)"), "{out}");
    let bond = state(&g).bonds[0].clone();
    assert_eq!((bond.count, bond.payout, bond.due_turn), (2, 20_000, -6));

    edit(&g, |s| s.bonds[0].due_turn = -100);
    let (result, out) = session(
        &g,
        "alice",
        START + 4_000,
        &format!("{TO_BANK}Q{AFTER_BANK}"),
    );
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("Your Galactic Treasury Bonds have returned your investment, giving you 20,000 credits in the bank."),
        "{out}"
    );
    let state = state(&g);
    assert!(state.bonds.is_empty());
    assert_eq!(state.empires[0].bank, 20_000);
}

#[test]
fn player_bonds_pay_their_holder_and_tell_their_issuer() {
    let g = galaxy(13);
    // Bob offers 5 bonds at the first configuration's terms.
    let bob = format!("Second\n\n{TO_BANK}BCy\n\n\n\n\n5\nQQ{AFTER_BANK}");
    let (result, out) = session(&g, "bob", START + 10, &bob);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("You are not currently offering any bonds."),
        "{out}"
    );
    let offer = state(&g).empire_of("bob").unwrap().bonds.clone();
    assert_eq!(
        (
            offer.name.as_str(),
            offer.price,
            offer.payout,
            offer.max_outstanding
        ),
        ("Second Bonds", 8_500, 10_000, 5)
    );
    let bob_money = state(&g).empire_of("bob").unwrap().money;

    // Alice buys 3.
    let alice = format!("{CREATE}{TO_BANK}I23\nQ{AFTER_BANK}");
    let (result, out) = session(&g, "alice", START + 20, &alice);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("[2] Second Bonds (Second)"), "{out}");
    assert!(
        out.contains("These bonds are available for 8500 credits."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empire_of("bob").unwrap().money, bob_money + 25_500);
    assert_eq!(s.empire_of("bob").unwrap().bonds.outstanding, 3);
    assert_eq!((s.bonds[0].count, s.bonds[0].payout), (3, 30_000));

    // Due: Alice is paid on her turn, Bob is told on his.
    edit(&g, |s| s.bonds[0].due_turn = -100);
    let (result, out) = session(
        &g,
        "alice",
        START + 4_000,
        &format!("{TO_BANK}Q{AFTER_BANK}"),
    );
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("Your Second Bonds have returned your investment, giving you 30,000 credits in the bank."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empire_of("bob").unwrap().bonds.outstanding, 0);
    assert_eq!(s.notices.len(), 1);

    let (result, out) = session(&g, "bob", START + 4_100, &format!("{TO_BANK}Q{AFTER_BANK}"));
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("30,000 credits were taken from you to pay for for bond payoffs."),
        "{out}"
    );
    assert!(state(&g).notices.is_empty());
}

#[test]
fn the_daily_maintenance_draws_the_lottery_and_backs_up() {
    let g = galaxy(21);
    // One ticket (10,000 credits; the empire has 10,033).
    let keys = format!("{CREATE}4y1\n{NEXT_TURN}nQ");
    let (result, out) = session(&g, "alice", START + 10, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("The jackpot is currently 3,000,000 credits."),
        "{out}"
    );
    assert!(
        out.contains("You have bought 1 tickets for tomorrow's lottery."),
        "{out}"
    );
    assert_eq!(state(&g).galaxy.lottery_tickets, 1);
    assert!(!g.dir.backup("andromeda").exists());

    // The day's newspaper (Daily News, today; yesterday held the reset).
    let (result, out) = session(&g, "alice", START + DAY, "3012QQ");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Making backups..."), "{out}");
    assert!(out.contains("   The Galactic Star"), "{out}");
    assert!(out.contains("The game was reset."), "{out}");
    assert!(
        out.contains("The news file from 2 days ago is missing."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(
        (s.galaxy.lottery_tickets, s.galaxy.lottery_winner),
        (0, Some(0))
    );
    assert_eq!(s.empires[0].bank, 3_011_000);
    // The winner hears of it when playing.
    let (_, out) = session(&g, "alice", START + DAY + 10, "4\n");
    assert!(
        out.contains("You've won the Super Daily Lottery!!!"),
        "{out}"
    );
    assert!(out.contains("3,011,000 credits has been placed in your bank account."));
    // The backup holds the galaxy as it was before the day's changes.
    let backup = GalaxyDb::open(&g.dir.backup("andromeda"))
        .unwrap()
        .load()
        .unwrap();
    assert_eq!(backup.galaxy.lottery_tickets, 1);
}

#[test]
fn sre_maint_skips_a_galaxy_in_play() {
    let g = galaxy(22);
    let held = GalaxyLock::try_acquire(&g.dir.lock_file("andromeda"), "alice", START)
        .unwrap()
        .unwrap();
    let mut term = ScriptedTerm::new("");
    crate::maint(&mut Console::new(&mut term), &g.dir, None).unwrap();
    let out = term.plain_output();
    assert!(out.contains("alice is playing andromeda since"), "{out}");
    assert!(out.contains("try again later"), "{out}");
    drop(held);

    let mut term = ScriptedTerm::new("");
    crate::maint(&mut Console::new(&mut term), &g.dir, None).unwrap();
    assert!(!term.plain_output().contains("is playing"));
    let mut term = ScriptedTerm::new("");
    let result = crate::maint(&mut Console::new(&mut term), &g.dir, Some("Nowhere".into()));
    assert!(matches!(result, Err(AppError::Stopped)));
}

/// Two empires, Gregorious (alice, slot 0) and Second (bob, slot 1).
fn two_players(seed: u64) -> Galaxy {
    let g = galaxy(seed);
    session(&g, "alice", START + 10, &format!("{CREATE}Q"))
        .0
        .unwrap();
    session(&g, "bob", START + 20, "Second\n\nQ").0.unwrap();
    g
}

#[test]
fn a_custom_treaty_proposed_accepted_and_broken() {
    let g = two_players(31);
    // Bob proposes a Custom Treaty to Gregorious: 14 days, 10 % / 10 %.
    let (result, out) = session(&g, "bob", START + 30, "9PA7\n10\n10\nQQ");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("This treaty will provide 10% soldier defense and 10% cruiser defense."));
    assert!(
        out.contains("Custom Treaty: proposed for 14 days."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empires[0].treaties[1].pending, PendingAction::Proposed);
    assert_eq!(s.empires[1].treaties[0].kind, TreatyKind::NoRelations);

    // Gregorious accepts.
    let (result, out) = session(&g, "alice", START + 40, "9\nQQ");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("Second proposes a Custom Treaty for 14 days."),
        "{out}"
    );
    assert!(out.contains("It involves 10% soldier defense and 10% cruiser defense."));
    assert!(out.contains("Treaty Accepted"), "{out}");

    // Bob hears of it (issue #5's message), then breaks the treaty.
    let (result, out) = session(&g, "bob", START + 50, "9BAQQ");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("Gregorious accepts the Custom Treaty (10%/10%)."),
        "{out}"
    );
    assert!(
        out.contains("You send word that you wish to break the treaty."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empires[1].treaties[0].kind, TreatyKind::Custom);
    assert_eq!(s.empires[0].treaties[1].pending, PendingAction::Broken);

    // Gregorious learns it; both entries are cleared (issue #6).
    let (result, out) = session(&g, "alice", START + 60, "9VQQ");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("Second has dishonorably broken a treaty with you!"),
        "{out}"
    );
    assert!(
        out.contains("You have no relations with other empires."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empires[0].treaties[1], Treaty::default());
    assert_eq!(s.empires[1].treaties[0], Treaty::default());
}

#[test]
fn a_trade_deal_sent_accepted_and_paid() {
    let g = two_players(32);
    // Out of protection, with a treaty, and Second with soldiers to sell.
    edit(&g, |s| {
        let trade = Treaty {
            days_left: 10,
            kind: TreatyKind::FreeTrade,
            ..Treaty::default()
        };
        s.empires[0].treaties[1] = trade;
        s.empires[1].treaties[0] = trade;
        for e in &mut s.empires {
            e.turn = 1;
            e.next_allowance = 99;
        }
        s.empires[1].soldiers = 500;
        s.empires[1].carriers = 2;
    });
    // Second: a turn, then at the end of it trades 100 soldiers for 5000
    // credits. (Second has an army to feed: one more Enter.)
    let keys = "4\n\nB\nC\n\nQQ".to_string() + "TA1100\n\n45000\n\n\n" + "NnQ";
    let (result, out) = session(&g, "bob", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Current fleet requires 1 carriers."), "{out}");
    assert!(out.contains("Trading fleet sent."), "{out}");
    let s = state(&g);
    assert_eq!(s.deals.len(), 1);
    let bob = s.empire_of("bob").unwrap();
    assert_eq!(bob.goods_in_transit, 100);
    let bob_soldiers = bob.soldiers;

    // Gregorious accepts at the start of a turn.
    let alice_before = s.empire_of("alice").unwrap().clone();
    // Lottery, the deal, then a turn feeding the soldiers just received.
    let keys = "4\nY\nB\nC\n\nQQ".to_string() + "nQ" + "nQ";
    let (result, out) = session(&g, "alice", START + 40, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Second has sent a trading deal:"), "{out}");
    assert!(
        out.contains("In return for 100 soldiers, you must send back 5000 credits."),
        "{out}"
    );
    let s = state(&g);
    let alice = s.empire_of("alice").unwrap();
    assert!(alice.soldiers >= alice_before.soldiers + 100);
    assert_eq!(s.empire_of("bob").unwrap().goods_in_transit, 0);

    // Second is paid on its next turn.
    let money = s.empire_of("bob").unwrap().money;
    let (result, out) = session(&g, "bob", START + 50, "4\nQ");
    assert!(matches!(result, Err(AppError::Quit)), "{result:?}");
    assert!(
        out.contains("Gregorious accepted your trade agreement."),
        "{out}"
    );
    let s = state(&g);
    assert!(s.deals.is_empty());
    let bob = s.empire_of("bob").unwrap();
    assert!(bob.money >= money + 5_000, "{} {}", bob.money, money);
    // Only the demanded credits came back; the soldiers stayed sold.
    assert_eq!(bob.soldiers, bob_soldiers);
}

/// Two empires out of protection; Gregorious with an army.
fn armed_galaxy(seed: u64) -> Galaxy {
    let g = two_players(seed);
    edit(&g, |s| {
        for e in &mut s.empires {
            e.turn = 1;
            e.next_allowance = 99;
        }
        let a = &mut s.empires[0];
        a.soldiers = 20_000;
        a.generals = 500;
        a.fighters = 10_000;
        a.carriers = 100;
        a.heavy_cruisers = 3_000;
        a.light_cruisers = 3_000;
        a.food = 100_000;
        a.money = 5_000_000;
    });
    g
}

/// Gregorious's turn up to the attack menu: play, pay, buy food, feed the
/// people and the army, leave the bank and Government Spending (no
/// agents, so no covert operations menu), then Attack at the end of the
/// turn.
const TO_ATTACK: &str = "4\n\nB\nC\n\nQQA";

#[test]
fn an_invasion_and_the_defenders_report() {
    let g = armed_galaxy(41);
    let before = state(&g);
    let keys = format!("{TO_ATTACK}1B>\n>\n>\n>\nQNnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    // (A new empire of 40 million drafts 40 / 100 × 5 = 0 soldiers.)
    assert!(out.contains("You have won the battle!"), "{out}");
    let s = state(&g);
    let taken = before.empires[1].planets.total() - s.empires[1].planets.total();
    assert!(taken > 0);
    assert!(
        out.contains(&format!("You capture {taken} planets")),
        "{out}"
    );
    assert_eq!(s.notices.len(), 1);

    // Second learns of it at its next turn.
    let (_, out) = session(&g, "bob", START + 40, "4\n");
    assert!(
        [
            "demolished your empire",
            "invaded your empire",
            "considerable damage",
            "defeated your forces"
        ]
        .iter()
        .any(|phrase| out.contains(&format!("Gregorious {phrase}")) || out.contains(phrase)),
        "{out}"
    );
    assert!(out.contains(&format!("You lost {taken} planets")), "{out}");
    assert!(state(&g).notices.is_empty());
}

#[test]
fn allies_cannot_attack_each_other() {
    let g = armed_galaxy(42);
    edit(&g, |s| {
        let pact = Treaty {
            days_left: 10,
            kind: TreatyKind::MinorAlliance,
            soldiers_percent: 20,
            cruisers_percent: 20,
            ..Treaty::default()
        };
        s.empires[0].treaties[1] = pact;
        s.empires[1].treaties[0] = pact;
    });
    let keys = format!("{TO_ATTACK}1BQNnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("You have a Minor Alliance Pact with Second."),
        "{out}"
    );
    assert!(
        out.contains("You cannot attack your allies unless you first break the treaty from the Diplomacy Menu."),
        "{out}"
    );
    assert!(state(&g).notices.is_empty());
}

#[test]
fn a_guerilla_ambush() {
    let g = armed_galaxy(43);
    let keys = format!("{TO_ATTACK}2B5000\n\nQNnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("A battle to the death..."), "{out}");
    assert!(
        out.contains("without revealing your identity") || out.contains("discovered and reported"),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empires[0].attacks, 1);
    assert_eq!(s.notices.len(), 1);
    let (_, out) = session(&g, "bob", START + 40, "4\n");
    assert!(out.contains("guerilla invasion of your empire!"), "{out}");
}

#[test]
fn a_nuclear_bomb() {
    let g = armed_galaxy(44);
    let keys = format!("{TO_ATTACK}5QNnQ");
    let (_, out) = session(&g, "alice", START + 30, &keys);
    assert!(out.contains("You have no nuclear weapons!"), "{out}");

    edit(&g, |s| {
        s.empires[0].weapons = sre_core::empire::weapon::NUCLEAR_BOMB
    });
    // A new session: decline the lottery, play up to the attack menu, drop
    // the bomb on Second.
    let keys = "4\n\nB\nC\n\nQQ5ByQNnQ";
    let (result, out) = session(&g, "alice", START + 40, keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("with the Nuclear Bomb!"), "{out}");
    let s = state(&g);
    assert_eq!(s.empires[0].weapons, 0);
    assert_eq!(s.galaxy.nuclear_power, 270);
}

#[test]
fn the_pirate_teams_are_created_and_spied_on() {
    let g = armed_galaxy(45);
    let keys = format!("{TO_ATTACK}4NnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Spy Report on Pirate Teams"), "{out}");
    let s = state(&g);
    assert_eq!(s.pirates.len(), 9);
    for p in &s.pirates {
        assert!(out.contains(&format!("{}  ", p.number)), "{out}");
    }
    // The spy report ends the attack menu: "n" answered the next question.
    assert_eq!(s.empires[0].attacks, 0);
}

#[test]
fn a_pirate_raid_brings_home_the_plunder() {
    let g = armed_galaxy(46);
    edit(&g, |s| {
        let mut teams = sre_core::pirate::create_teams(START, &mut sre_core::rng::Rng::new(1, 1));
        let team = &mut teams[0];
        team.soldiers = 500;
        team.fighters = 300;
        team.heavy_cruisers = 100;
        team.food = 40_000;
        team.credits = 600_000;
        team.planets[sre_core::planets::PlanetType::Ore as usize] = 30;
        s.pirates = teams;
    });
    let before = state(&g);
    // Team 1; a tenth of the money; every soldier, fighter and cruiser.
    let keys = format!("{TO_ATTACK}31\n\n\n\nNnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Specify your attack fleet:"), "{out}");
    assert!(out.contains("You captured"), "{out}");
    let s = state(&g);
    let (team, alice) = (&s.pirates[0], &s.empires[0]);
    assert_eq!((team.food, team.credits), (0, 0));
    assert_eq!(team.grudges[0], 1);
    assert!(alice.planets.total() > before.empires[0].planets.total());
    // A raid is not counted against the attack limit.
    assert_eq!(alice.attacks, 0);
}

#[test]
fn the_weapon_traders_sell_to_spymasters() {
    let g = armed_galaxy(47);
    edit(&g, |s| {
        // Agents by the million: every trader calls (the overpopulation of
        // agents kills some first).
        s.empires[0].agents = 10_000_000;
        s.empires[0].money = 5_000_000;
        s.empires[0].bank = 0;
    });
    // Play; buy the bomb and the chemicals (no psionic bomb at 10,000,000).
    // With agents, the covert operations menu is left too.
    let keys = "4\nyy\nB\nC\n\nQQQA".to_string();
    let keys = format!("{keys}QNnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("who offers you a Nuclear Bomb!"), "{out}");
    assert!(
        out.contains(
            "You have bought one barrel of chemicals from the underground trading market."
        ),
        "{out}"
    );
    assert!(
        out.contains("You tell him that you cannot afford it."),
        "{out}"
    );
    let weapons = state(&g).empires[0].weapons;
    use sre_core::empire::weapon;
    assert_eq!(weapons & 7, weapon::NUCLEAR_BOMB | weapon::CHEMICALS);
}

/// Gregorious's turn up to the covert operations.
const TO_COVERT: &str = "4\n\nB\nC\n\n";
/// After them: the bank, Government Spending, no trade, no attack, stop.
const AFTER_COVERT: &str = "QQnQnQ";

fn covert_galaxy(seed: u64) -> Galaxy {
    let g = armed_galaxy(seed);
    edit(&g, |s| {
        s.empires[0].agents = 1_000;
        // Room for them and the 500 generals (step 9's overpopulation).
        s.empires[0].planets[sre_core::planets::PlanetType::Government].count = 20;
        // So many agents draw the weapon traders; owning the weapons keeps
        // them away.
        s.empires[0].weapons = 7;
    });
    g
}

#[test]
fn a_spy_reports_and_one_bombing_per_empire_per_turn() {
    let g = covert_galaxy(51);
    // A spy, a bombing, and a second bombing of Second, refused.
    let keys = format!("{TO_COVERT}1B\n6B\n6BQ{AFTER_COVERT}");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Chance of success:  "), "{out}");
    assert!(
        out.contains("Spy results are...") || out.contains("publicly executed!"),
        "{out}"
    );
    if out.contains("Spy results are...") {
        assert!(out.contains("-*Second*-"), "{out}");
    }
    assert!(
        out.contains("But you have already performed that covert op on that empire!  Limit one empire per turn."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empires[0].covert_done[5], 1 << 1, "the bombing");
    assert_eq!(s.empires[0].covert_done[0], 0, "spying is not limited");
}

#[test]
fn hostages_are_taken_at_the_targets_turn() {
    let g = covert_galaxy(52);
    edit(&g, |s| s.empires[1].money = 700_000);
    let keys = format!("{TO_COVERT}8B\nQ{AFTER_COVERT}");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("You have sent a covert agent to Second to take hostages."),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.missions.len(), 1);
    assert_eq!(s.empires[0].agents, 999);
    edit(&g, |s| s.missions[0].success = true);

    let (_, out) = session(&g, "bob", START + 40, "4\n");
    assert!(
        out.contains("Terrorists took hostages and you had to pay"),
        "{out}"
    );
    let s = state(&g);
    assert!(s.missions.is_empty());
    assert_eq!(s.empires[0].agents, 1_000, "the agent came back");

    let (_, out) = session(&g, "alice", START + 50, "4\n");
    assert!(
        out.contains("Your covert agent succeeded in taking"),
        "{out}"
    );
    assert!(
        out.contains("credits from Second as ransom for hostages."),
        "{out}"
    );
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

#[test]
fn a_message_is_read_and_answered() {
    let g = two_players(61);
    // Gregorious writes to Second (B), not anonymously.
    let keys = "7B\nHello Second,\nhow are you?\n/S\n\nQ";
    let (result, out) = session(&g, "alice", START + 30, keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Destinations: Second"), "{out}");
    assert!(out.contains("You have 99 lines for the message."), "{out}");
    assert!(out.contains("Message sent."), "{out}");
    assert_eq!(state(&g).messages.len(), 1);

    // Second reads it from the Galaxy Menu and replies.
    let keys = "6R\nThanks!\n/S\n\nQ";
    let (result, out) = session(&g, "bob", START + 40, keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("From:    Gregorious"), "{out}");
    assert!(out.contains("how are you?"), "{out}");
    assert!(out.contains("Destinations: Gregorious"), "{out}");
    let s = state(&g);
    // The original left Second's mail; the reply waits for Gregorious.
    assert_eq!(s.messages.len(), 1);
    assert_eq!(s.messages[0].addressees(), [0]);

    // Gregorious reads it at the start of the first turn, and keeps it.
    let keys = format!("4\n{}", &ONE_TURN[1..]);
    let (result, out) = session(&g, "alice", START + 50, &format!("{keys}nQ"));
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("Thanks!"), "{out}");
    assert_eq!(state(&g).messages.len(), 1);
    // Under protection there is no trading at the end of the turn.
    assert!(
        out.contains("Do you wish to [A]ttack, send a [M]essage, or [N]one?"),
        "{out}"
    );
}

#[test]
fn an_anonymous_public_post() {
    let g = two_players(62);
    // A public post (*), anonymous, up for 3 days.
    let keys = "7*Hear ye!\n/S\ny3\nQ";
    let (result, out) = session(&g, "alice", START + 30, keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    let s = state(&g);
    assert!(s.messages[0].public && s.messages[0].anonymous);
    assert_eq!(s.messages[0].expires, Some(START + 30 + 3 * 86_400));

    let (result, out) = session(&g, "bob", START + 40, "6DQ");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("From:    <Anonymous>"), "{out}");
    assert!(out.contains("(Public Message)"), "{out}");
    assert!(!out.contains("Gregorious"), "{out}");
    let (_, out) = session(&g, "bob", START + 50, "6Q");
    assert!(out.contains("You have no messages."), "{out}");
    let (_, out) = session(&g, "alice", START + 60, "6\nQ");
    assert!(out.contains("Hear ye!"), "{out}");
    // Gone after its days.
    let (_, out) = session(&g, "alice", START + 30 + 3 * 86_400, "6Q");
    assert!(out.contains("You have no messages."), "{out}");
}

#[test]
fn a_planted_spy_reports_the_next_message() {
    let g = covert_galaxy(63);
    // Infiltration (7), Intercept Messages (I), on Second (B).
    let keys = format!("{TO_COVERT}7IB\nQ{AFTER_COVERT}");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    let planted = out.contains("Your spy was has been planted.");
    assert!(planted || out.contains("publicly executed!"), "{out}");
    let s = state(&g);
    assert_eq!(s.empires[0].agents, 999, "the agent stays planted");
    if !planted {
        assert_eq!(s.notices.len(), 1);
        return;
    }
    assert_eq!(s.empires[1].intercepts[0], 1);

    // Second writes to itself; Gregorious's spy reports it.
    let (result, _) = session(&g, "bob", START + 40, "7B\nOur plans\n/S\n\nQ");
    assert!(result.is_ok());
    assert_eq!(state(&g).empires[1].intercepts[0], 0);
    let (_, out) = session(&g, "alice", START + 50, "6\nQ");
    assert!(out.contains("(reported by a spy)"), "{out}");
    assert!(out.contains("Our plans"), "{out}");
}

#[test]
fn a_bribed_agent_and_its_double_agent_alert() {
    let g = covert_galaxy(64);
    edit(&g, |s| s.empires[1].agents = 50);
    // Bribe spy (9) on Second (B).
    let keys = format!("{TO_COVERT}9B\nQ{AFTER_COVERT}");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    let s = state(&g);
    if out.contains("Your covert agent was executed!") {
        assert_eq!(s.empires[0].agents, 999);
        assert_eq!(s.notices.len(), 1);
        return;
    }
    assert!(
        out.contains("You have successfully bribed an agent from Second."),
        "{out}"
    );
    assert_eq!(s.empires[0].bribed, 1 << 1);
    // Bribing is not limited: nothing is recorded against Second.
    assert_eq!(s.empires[0].covert_done, [0; 9]);
}

#[test]
fn the_double_agents_alert_and_the_hunt() {
    // Second's turn after Gregorious bribed one of its agents. The alert
    // comes 1 time in 3: the first galaxy where it comes is checked.
    for seed in 70..100 {
        let g = two_players(seed);
        edit(&g, |s| {
            s.empires[0].bribed = 1 << 1;
            s.empires[1].agents = 10;
            s.empires[1].money = 100_000;
        });
        // Play, pay, feed; Government Spending; at the alert, Find (1).
        let keys = "4\n\nB\nC\nQQQ1QnQ";
        let (_, out) = session(&g, "bob", START + 30, keys);
        if !out.contains("ALERT!  Double Agents") {
            assert_eq!(state(&g).empires[0].bribed, 1 << 1);
            continue;
        }
        assert!(out.contains("is actually a double-spy"), "{out}");
        assert!(!out.contains("You can not afford to do that!"), "{out}");
        let s = state(&g);
        if out.contains("You found an agent from Gregorious.") {
            assert!(out.contains("You found a total of 1 double-spy."), "{out}");
            assert_eq!(s.empires[0].bribed, 0);
        } else {
            assert!(
                out.contains("You found a total of 0 double-spies."),
                "{out}"
            );
            assert_eq!(s.empires[0].bribed, 1 << 1);
        }
        return;
    }
    panic!("no alert in 30 galaxies");
}

#[test]
fn treaty_partners_can_only_be_spied_on() {
    let g = covert_galaxy(65);
    edit(&g, |s| {
        let pact = Treaty {
            days_left: 10,
            kind: TreatyKind::MinorAlliance,
            ..Treaty::default()
        };
        s.empires[0].treaties[1] = pact;
        s.empires[1].treaties[0] = pact;
    });
    // Bombing (6): no empire to choose; then a spy (1) on Second.
    let keys = format!("{TO_COVERT}61B\nQ{AFTER_COVERT}");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(
        out.contains("No other empire can be chosen for that."),
        "{out}"
    );
    assert!(out.contains("Chance of success:  "), "{out}");
}

#[test]
fn an_invasion_makes_the_news() {
    let g = armed_galaxy(48);
    let keys = format!("{TO_ATTACK}1B>\n>\n>\n>\nQNnQ");
    let (result, out) = session(&g, "alice", START + 30, &keys);
    assert!(result.is_ok(), "{result:?}\n{out}");
    // Second reads the New News (2) from the Galaxy Menu.
    let (result, out) = session(&g, "bob", START + 40, "2Q");
    assert!(result.is_ok(), "{result:?}\n{out}");
    assert!(out.contains("New news since "), "{out}");
    assert!(
        [
            "pulverized",
            "devastated",
            "demolished",
            "invaded",
            "defeated",
            "completely destroyed",
            "unsuccessfully attacked"
        ]
        .iter()
        .any(
            |verb| out.contains(&format!("Gregorious{} {verb} ", "\u{2069}"))
                || out.contains(&format!(" {verb} "))
        ),
        "{out}"
    );
    let s = state(&g);
    assert_eq!(s.empires[1].last_news, START + 40);
    let (_, out) = session(&g, "bob", START + 50, "2Q");
    assert!(!out.contains(" invaded "), "read once: {out}");
}
