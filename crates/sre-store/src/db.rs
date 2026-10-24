//! A galaxy's SQLite database: the galaxy, its empires and the RNG state.
//!
//! The original's binary records (`docs/formats/`) give the field meanings
//! only; the tables are our own. The game saves after every turn step,
//! each save in one transaction (`docs/DESIGN.md`, "Concurrency").

use std::path::Path;

use rusqlite::{Connection, OpenFlags, Row, Transaction, params};
use sre_core::MAX_EMPIRES;
use sre_core::bonds::{Bond, Issuer};
use sre_core::covert::{Mission, Operation};
use sre_core::empire::{BondOffer, Empire, SupplyAllocation, TurnState, TurnStep};
use sre_core::galaxy::{Galaxy, GalaxySettings};
use sre_core::maintenance::RateChange;
use sre_core::message::{Message, Recipient};
use sre_core::news::{InvasionVerb, News, NewsKind, Paper, PirateName};
use sre_core::notice::{Notice, NoticeKind};
use sre_core::pirate::Pirate;
use sre_core::planets::PlanetType;
use sre_core::rng::RngState;
use sre_core::trade::{Deal, Goods, Status};
use sre_core::treaty::{PendingAction, Treaty, TreatyKind};

use crate::error::{Result, StoreError};

/// The schema version this program writes (`PRAGMA user_version`).
pub const SCHEMA_VERSION: i64 = 10;

/// The scripts that bring version n - 1 to version n, for n = 1, 2, ...
const MIGRATIONS: [&str; 10] = [
    r#"
CREATE TABLE galaxy (
    id                   INTEGER PRIMARY KEY CHECK (id = 1),
    name                 TEXT    NOT NULL,
    inflation            INTEGER NOT NULL,
    days_per_interval    INTEGER NOT NULL,
    turns_per_interval   INTEGER NOT NULL,
    protection_turns     INTEGER NOT NULL,
    galactic_tax_rate    INTEGER NOT NULL,
    planets_per_turn     INTEGER NOT NULL,
    regeneration_seconds INTEGER NOT NULL,
    started              INTEGER NOT NULL,
    last_daily           INTEGER NOT NULL,
    last_hourly          INTEGER NOT NULL,
    last_regeneration    INTEGER NOT NULL,
    food_market          INTEGER NOT NULL,
    planets_market       INTEGER NOT NULL,
    coordinator_treasury INTEGER NOT NULL,
    interest_rate        INTEGER NOT NULL
);
CREATE TABLE rng (
    id        INTEGER PRIMARY KEY CHECK (id = 1),
    state     INTEGER NOT NULL,
    increment INTEGER NOT NULL
);
CREATE TABLE empire (
    slot                    INTEGER PRIMARY KEY CHECK (slot BETWEEN 0 AND 24),
    name                    TEXT    NOT NULL UNIQUE COLLATE NOCASE,
    owner                   TEXT    NOT NULL UNIQUE,
    created                 INTEGER NOT NULL,
    last_played             INTEGER NOT NULL,
    soldiers                INTEGER NOT NULL,
    fighters                INTEGER NOT NULL,
    defense_stations        INTEGER NOT NULL,
    heavy_cruisers          INTEGER NOT NULL,
    carriers                INTEGER NOT NULL,
    generals                INTEGER NOT NULL,
    light_cruisers          INTEGER NOT NULL,
    agents                  INTEGER NOT NULL,
    goods_in_transit        INTEGER NOT NULL,
    army_effectiveness      INTEGER NOT NULL,
    command_ship            INTEGER NOT NULL,
    score                   INTEGER NOT NULL,
    money                   INTEGER NOT NULL,
    population              INTEGER NOT NULL,
    pollution               INTEGER NOT NULL,
    food                    INTEGER NOT NULL,
    violence                INTEGER NOT NULL,
    turn                    INTEGER NOT NULL,
    turns_used              INTEGER NOT NULL,
    turns_per_interval      INTEGER NOT NULL,
    next_allowance          INTEGER NOT NULL,
    bank                    INTEGER NOT NULL,
    loan_payment            INTEGER NOT NULL,
    tax_rate                INTEGER NOT NULL,
    draft_rate              INTEGER NOT NULL,
    coordinator_favor       INTEGER NOT NULL,
    efficiency              INTEGER NOT NULL,
    taxable_income          INTEGER NOT NULL,
    research                INTEGER NOT NULL,
    supply_soldiers         INTEGER NOT NULL,
    supply_fighters         INTEGER NOT NULL,
    supply_defense_stations INTEGER NOT NULL,
    supply_heavy_cruisers   INTEGER NOT NULL,
    supply_carriers         INTEGER NOT NULL,
    supply_generals         INTEGER NOT NULL,
    inactive_days_left      INTEGER NOT NULL,
    turn_step               INTEGER NOT NULL,
    planned_civil_war       INTEGER NOT NULL,
    insurgents              INTEGER NOT NULL,
    army_shortfall          INTEGER NOT NULL,
    effectiveness_change    INTEGER NOT NULL,
    effectiveness_after_pay INTEGER NOT NULL,
    insurgent_strength      INTEGER NOT NULL,
    planets_bought          INTEGER NOT NULL
);
CREATE TABLE empire_planets (
    slot               INTEGER NOT NULL REFERENCES empire (slot) ON DELETE CASCADE,
    type               INTEGER NOT NULL CHECK (type BETWEEN 0 AND 9),
    count              INTEGER NOT NULL,
    base_production    INTEGER NOT NULL,
    current_production INTEGER NOT NULL,
    civil_war_plan     INTEGER NOT NULL,
    PRIMARY KEY (slot, type)
);
-- Only the entries that differ from "No Relations, nothing pending".
CREATE TABLE empire_treaty (
    slot              INTEGER NOT NULL REFERENCES empire (slot) ON DELETE CASCADE,
    other             INTEGER NOT NULL CHECK (other BETWEEN 0 AND 24),
    days_left         INTEGER NOT NULL,
    kind              INTEGER NOT NULL,
    pending           INTEGER NOT NULL,
    cruisers_percent  INTEGER NOT NULL,
    soldiers_percent  INTEGER NOT NULL,
    PRIMARY KEY (slot, other)
);
"#,
    // Version 2: the Solar Bank's bonds, and notices for absent empires.
    r#"
ALTER TABLE empire ADD COLUMN bond_name             TEXT    NOT NULL DEFAULT '';
ALTER TABLE empire ADD COLUMN bond_outstanding      INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN bond_max_outstanding  INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN bond_price            INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN bond_payout           INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN bond_hours            INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN bond_turns            INTEGER NOT NULL DEFAULT 0;
-- issuer_kind: 0 Treasury, 1 an empire (issuer = its slot), 2 gone, 3 settled.
CREATE TABLE bond (
    id          INTEGER PRIMARY KEY,
    holder      INTEGER NOT NULL CHECK (holder BETWEEN 0 AND 24),
    issuer_kind INTEGER NOT NULL CHECK (issuer_kind BETWEEN 0 AND 3),
    issuer      INTEGER CHECK (issuer BETWEEN 0 AND 24),
    name        TEXT    NOT NULL,
    count       INTEGER NOT NULL,
    payout      INTEGER NOT NULL,
    due_time    INTEGER NOT NULL,
    due_turn    INTEGER NOT NULL
);
-- kind: 0 bond payoff (amount = credits, flag = assets sold).
CREATE TABLE notice (
    id        INTEGER PRIMARY KEY,
    recipient INTEGER NOT NULL CHECK (recipient BETWEEN 0 AND 24),
    time      INTEGER NOT NULL,
    kind      INTEGER NOT NULL,
    amount    INTEGER NOT NULL,
    flag      INTEGER NOT NULL
);
"#,
    // Version 3: the daily maintenance (Masters, lottery, weapon supplies).
    r#"
ALTER TABLE galaxy ADD COLUMN solar_master     INTEGER;
ALTER TABLE galaxy ADD COLUMN planet_master    INTEGER;
ALTER TABLE galaxy ADD COLUMN weapons_master   INTEGER;
ALTER TABLE galaxy ADD COLUMN lottery_tickets  INTEGER NOT NULL DEFAULT 0;
ALTER TABLE galaxy ADD COLUMN lottery_winner   INTEGER;
ALTER TABLE galaxy ADD COLUMN lottery_prize    INTEGER NOT NULL DEFAULT 0;
ALTER TABLE galaxy ADD COLUMN nuclear_power    INTEGER NOT NULL DEFAULT 300;
ALTER TABLE galaxy ADD COLUMN nuclear_divisor  INTEGER NOT NULL DEFAULT 20;
ALTER TABLE galaxy ADD COLUMN psionic_price    INTEGER NOT NULL DEFAULT 10000000;
ALTER TABLE empire ADD COLUMN tournament_points INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN lottery_tickets   INTEGER NOT NULL DEFAULT 0;
"#,
    // Version 4: trade deals. status: 0 pending, 1 accepted, 2 rejected,
    // 3 returned. Goods in the order of sre_core::trade::Goods.
    r#"
CREATE TABLE deal (
    id                    INTEGER PRIMARY KEY,
    sender                INTEGER NOT NULL CHECK (sender BETWEEN 0 AND 24),
    receiver              INTEGER NOT NULL CHECK (receiver BETWEEN 0 AND 24),
    status                INTEGER NOT NULL CHECK (status BETWEEN 0 AND 3),
    days_left             INTEGER NOT NULL,
    offer_soldiers        INTEGER NOT NULL,
    offer_fighters        INTEGER NOT NULL,
    offer_heavy_cruisers  INTEGER NOT NULL,
    offer_generals        INTEGER NOT NULL,
    offer_carriers        INTEGER NOT NULL,
    offer_credits         INTEGER NOT NULL,
    offer_food            INTEGER NOT NULL,
    offer_agents          INTEGER NOT NULL,
    demand_soldiers       INTEGER NOT NULL,
    demand_fighters       INTEGER NOT NULL,
    demand_heavy_cruisers INTEGER NOT NULL,
    demand_generals       INTEGER NOT NULL,
    demand_carriers       INTEGER NOT NULL,
    demand_credits        INTEGER NOT NULL,
    demand_food           INTEGER NOT NULL,
    demand_agents         INTEGER NOT NULL
);
"#,
    // Version 5: attacks. Notices get a sender and seven values (their
    // meaning by kind is in save_notices); empires their weapons and
    // attack count.
    r#"
CREATE TABLE notice_v5 (
    id        INTEGER PRIMARY KEY,
    recipient INTEGER NOT NULL CHECK (recipient BETWEEN 0 AND 24),
    time      INTEGER NOT NULL,
    kind      INTEGER NOT NULL,
    sender    INTEGER CHECK (sender BETWEEN 0 AND 24),
    v0 INTEGER NOT NULL, v1 INTEGER NOT NULL, v2 INTEGER NOT NULL, v3 INTEGER NOT NULL,
    v4 INTEGER NOT NULL, v5 INTEGER NOT NULL, v6 INTEGER NOT NULL
);
INSERT INTO notice_v5 (id, recipient, time, kind, sender, v0, v1, v2, v3, v4, v5, v6)
    SELECT id, recipient, time, kind, NULL, amount, flag, 0, 0, 0, 0, 0 FROM notice;
DROP TABLE notice;
ALTER TABLE notice_v5 RENAME TO notice;
ALTER TABLE empire ADD COLUMN weapons INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN attacks INTEGER NOT NULL DEFAULT 0;
"#,
    // Version 6: covert operations. Missions wait for the target's turn
    // (operation: sre_core::covert::Operation::code).
    r#"
CREATE TABLE mission (
    id        INTEGER PRIMARY KEY,
    sender    INTEGER NOT NULL CHECK (sender BETWEEN 0 AND 24),
    target    INTEGER NOT NULL CHECK (target BETWEEN 0 AND 24),
    operation INTEGER NOT NULL,
    framed    INTEGER CHECK (framed BETWEEN 0 AND 24),
    success   INTEGER NOT NULL
);
ALTER TABLE empire ADD COLUMN covert_targets INTEGER NOT NULL DEFAULT 0;
"#,
    // Version 7: the pirate teams (`PIRATE.II`). A galaxy without them gets
    // them at its next session.
    r#"
CREATE TABLE pirate (
    number           INTEGER PRIMARY KEY CHECK (number BETWEEN 1 AND 9),
    first_word       INTEGER NOT NULL,
    second_word      INTEGER NOT NULL,
    color            INTEGER NOT NULL CHECK (color BETWEEN 0 AND 15),
    last_growth      INTEGER NOT NULL,
    credits          INTEGER NOT NULL,
    food             INTEGER NOT NULL,
    soldiers         INTEGER NOT NULL,
    fighters         INTEGER NOT NULL,
    defense_stations INTEGER NOT NULL,
    heavy_cruisers   INTEGER NOT NULL,
    carriers         INTEGER NOT NULL,
    generals         INTEGER NOT NULL,
    agents           INTEGER NOT NULL
);
-- Only the planet types the team holds, and the grudges above zero.
CREATE TABLE pirate_planets (
    number INTEGER NOT NULL REFERENCES pirate (number) ON DELETE CASCADE,
    type   INTEGER NOT NULL CHECK (type BETWEEN 0 AND 9),
    count  INTEGER NOT NULL,
    PRIMARY KEY (number, type)
);
CREATE TABLE pirate_grudge (
    number INTEGER NOT NULL REFERENCES pirate (number) ON DELETE CASCADE,
    slot   INTEGER NOT NULL CHECK (slot BETWEEN 0 AND 24),
    grudge INTEGER NOT NULL,
    PRIMARY KEY (number, slot)
);
"#,
    // Version 8: messages (`MESSAGE.II`) and the spies planted to intercept
    // them (Empire `+0x2D3`, one byte per empire).
    r#"
CREATE TABLE message (
    id        INTEGER PRIMARY KEY,
    sender    INTEGER NOT NULL CHECK (sender BETWEEN 0 AND 24),
    from_name TEXT    NOT NULL,
    anonymous INTEGER NOT NULL,
    public    INTEGER NOT NULL,
    written   INTEGER NOT NULL,
    expires   INTEGER,
    body      TEXT    NOT NULL
);
CREATE TABLE message_recipient (
    message     INTEGER NOT NULL REFERENCES message (id) ON DELETE CASCADE,
    slot        INTEGER NOT NULL CHECK (slot BETWEEN 0 AND 24),
    intercepted INTEGER NOT NULL,
    PRIMARY KEY (message, slot)
);
-- Public messages a reader deleted from its reading.
CREATE TABLE message_dismissed (
    message INTEGER NOT NULL REFERENCES message (id) ON DELETE CASCADE,
    slot    INTEGER NOT NULL CHECK (slot BETWEEN 0 AND 24),
    PRIMARY KEY (message, slot)
);
ALTER TABLE empire ADD COLUMN intercepts BLOB NOT NULL DEFAULT x'';
"#,
    // Version 9: bribed agents (Empire `+0x243`, a bit per empire), and the
    // covert operations done, a set per operation (`+0x22F..`; nine
    // little-endian u32), replacing the column covert_targets, now unused.
    r#"
ALTER TABLE empire ADD COLUMN bribed INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN covert_done BLOB NOT NULL DEFAULT x'';
"#,
    // Version 10: the news (`NEWS0..9.MSG`), kept as data: a kind
    // (sre_store encoding), three texts and three numbers.
    r#"
CREATE TABLE news (
    id   INTEGER PRIMARY KEY,
    day  INTEGER NOT NULL,
    time INTEGER NOT NULL,
    kind INTEGER NOT NULL,
    a TEXT NOT NULL, b TEXT NOT NULL, c TEXT NOT NULL,
    v0 INTEGER NOT NULL, v1 INTEGER NOT NULL, v2 INTEGER NOT NULL
);
ALTER TABLE galaxy ADD COLUMN newspaper INTEGER NOT NULL DEFAULT 1;
ALTER TABLE galaxy ADD COLUMN news_day  INTEGER NOT NULL DEFAULT 0;
ALTER TABLE empire ADD COLUMN last_news INTEGER NOT NULL DEFAULT 0;
"#,
];

/// What belongs to the galaxy rather than one empire, saved as a whole.
#[derive(Debug, Clone, Copy)]
pub struct Shared<'a> {
    pub bonds: &'a [Bond],
    pub notices: &'a [Notice],
    pub deals: &'a [Deal],
    pub missions: &'a [Mission],
    pub pirates: &'a [Pirate],
    pub messages: &'a [Message],
    pub news: &'a [News],
}

/// Everything a galaxy database holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalaxyState {
    pub galaxy: Galaxy,
    /// By slot.
    pub empires: Vec<Empire>,
    pub bonds: Vec<Bond>,
    pub notices: Vec<Notice>,
    pub deals: Vec<Deal>,
    pub missions: Vec<Mission>,
    pub pirates: Vec<Pirate>,
    pub messages: Vec<Message>,
    pub news: Vec<News>,
    pub rng: RngState,
}

impl GalaxyState {
    /// The first slot without an empire, if the galaxy is not full.
    pub fn free_slot(&self) -> Option<usize> {
        (0..MAX_EMPIRES).find(|slot| self.empires.iter().all(|e| e.number != *slot))
    }

    pub fn empire_of(&self, owner: &str) -> Option<&Empire> {
        self.empires.iter().find(|e| e.owner == owner)
    }
}

#[derive(Debug)]
pub struct GalaxyDb {
    conn: Connection,
}

impl GalaxyDb {
    /// Creates a new galaxy database; refuses to overwrite one.
    pub fn create(path: &Path, galaxy: &Galaxy, rng: RngState) -> Result<GalaxyDb> {
        if path.exists() {
            return Err(StoreError::AlreadyExists);
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        )?;
        // SQLite creates its files 0644 whatever the umask; every player of
        // the shared directory writes the galaxy (group games).
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o664))?;
        let mut db = GalaxyDb::setup(conn)?;
        db.save(galaxy, &[], rng)?;
        Ok(db)
    }

    /// Opens an existing galaxy database, upgrading an older schema.
    pub fn open(path: &Path) -> Result<GalaxyDb> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        GalaxyDb::setup(conn)
    }

    /// An empty in-memory database, for tests.
    pub fn in_memory(galaxy: &Galaxy, rng: RngState) -> Result<GalaxyDb> {
        let mut db = GalaxyDb::setup(Connection::open_in_memory()?)?;
        db.save(galaxy, &[], rng)?;
        Ok(db)
    }

    fn setup(mut conn: Connection) -> Result<GalaxyDb> {
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        migrate(&mut conn)?;
        Ok(GalaxyDb { conn })
    }

    pub fn load(&self) -> Result<GalaxyState> {
        let galaxy = self
            .conn
            .query_row("SELECT * FROM galaxy WHERE id = 1", [], read_galaxy)
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => StoreError::NoGalaxy,
                e => e.into(),
            })??;
        let rng =
            self.conn
                .query_row("SELECT state, increment FROM rng WHERE id = 1", [], |row| {
                    Ok(RngState {
                        // SQLite integers are signed: the bits are kept as they are.
                        state: row.get::<_, i64>(0)? as u64,
                        increment: row.get::<_, i64>(1)? as u64,
                    })
                })?;
        let mut empires = Vec::new();
        let mut statement = self.conn.prepare("SELECT * FROM empire ORDER BY slot")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            empires.push(read_empire(row)?);
        }
        for empire in &mut empires {
            self.load_planets(empire)?;
            self.load_treaties(empire)?;
        }
        let bonds = self.load_bonds()?;
        let notices = self.load_notices()?;
        let deals = self.load_deals()?;
        let missions = self.load_missions()?;
        let pirates = self.load_pirates()?;
        let messages = self.load_messages()?;
        let news = self.load_news()?;
        Ok(GalaxyState {
            galaxy,
            empires,
            bonds,
            notices,
            deals,
            missions,
            pirates,
            messages,
            news,
            rng,
        })
    }

    /// Saves the galaxy, the given empires and the RNG state in one
    /// transaction. Empires not given are left as they are, and so are the
    /// bonds and notices.
    pub fn save(&mut self, galaxy: &Galaxy, empires: &[&Empire], rng: RngState) -> Result<()> {
        self.save_with(galaxy, empires, None, rng)
    }

    /// The same, and with `Some(shared)` all the galaxy's bonds, notices
    /// and deals, replacing those saved.
    pub fn save_with(
        &mut self,
        galaxy: &Galaxy,
        empires: &[&Empire],
        shared: Option<Shared>,
        rng: RngState,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        save_galaxy(&tx, galaxy)?;
        tx.execute(
            "INSERT INTO rng (id, state, increment) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET state = excluded.state, increment = excluded.increment",
            params![rng.state as i64, rng.increment as i64],
        )?;
        for empire in empires {
            save_empire(&tx, empire)?;
        }
        if let Some(shared) = shared {
            save_bonds(&tx, shared.bonds)?;
            save_notices(&tx, shared.notices)?;
            save_deals(&tx, shared.deals)?;
            save_missions(&tx, shared.missions)?;
            save_pirates(&tx, shared.pirates)?;
            save_messages(&tx, shared.messages)?;
            save_news(&tx, shared.news)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Writes a copy of the database to `path` (the daily backup), replacing
    /// an older copy.
    pub fn backup_to(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        let target = path
            .to_str()
            .ok_or_else(|| std::io::Error::other("the backup path is not UTF-8"))?;
        self.conn.execute("VACUUM INTO ?1", [target])?;
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o664))?;
        Ok(())
    }

    /// Erases an empire (its planets, treaties and notices go with it; its
    /// bonds are settled by `sre_core::bonds::forget_empire` and saved).
    pub fn delete_empire(&mut self, slot: usize) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM empire WHERE slot = ?1", [slot as i64])?;
        tx.execute("DELETE FROM notice WHERE recipient = ?1", [slot as i64])?;
        tx.commit()?;
        Ok(())
    }

    fn load_bonds(&self) -> Result<Vec<Bond>> {
        let mut statement = self.conn.prepare(
            "SELECT holder, issuer_kind, issuer, name, count, payout, due_time, due_turn
             FROM bond ORDER BY id",
        )?;
        let mut rows = statement.query([])?;
        let mut bonds = Vec::new();
        while let Some(row) = rows.next()? {
            let kind = narrow::<u8>(row, 1, "bond", "issuer_kind")?;
            let issuer: Option<i64> = row.get(2)?;
            let issuer = match (kind, issuer) {
                (0, _) => Issuer::Treasury,
                (1, Some(slot)) => {
                    Issuer::Empire(usize::try_from(slot).map_err(|_| bad("bond", "issuer", slot))?)
                }
                (2, _) => Issuer::Gone,
                (3, _) => Issuer::Settled,
                _ => return Err(bad("bond", "issuer_kind", kind.into())),
            };
            bonds.push(Bond {
                holder: narrow::<u8>(row, 0, "bond", "holder")? as usize,
                issuer,
                name: row.get(3)?,
                count: narrow(row, 4, "bond", "count")?,
                payout: narrow(row, 5, "bond", "payout")?,
                due_time: row.get(6)?,
                due_turn: narrow(row, 7, "bond", "due_turn")?,
            });
        }
        Ok(bonds)
    }

    fn load_news(&self) -> Result<Vec<News>> {
        let mut statement = self
            .conn
            .prepare("SELECT day, time, kind, a, b, c, v0, v1, v2 FROM news ORDER BY id")?;
        let mut rows = statement.query([])?;
        let mut news = Vec::new();
        while let Some(row) = rows.next()? {
            let code: i64 = row.get(2)?;
            let text = |i| row.get::<_, String>(i);
            let (a, b, c) = (text(3)?, text(4)?, text(5)?);
            let v = |i: usize| row.get::<_, i64>(6 + i);
            let (v0, v1, v2) = (v(0)?, v(1)?, v(2)?);
            let n = |x: i64| i32::try_from(x).map_err(|_| bad("news", "v", x));
            let small = |x: i64| u8::try_from(x).map_err(|_| bad("news", "v", x));
            let kind = match code {
                0 => NewsKind::Masthead(Paper::from_code(small(v0)?)),
                1 => NewsKind::Crops(small(v0)?),
                2 => NewsKind::Farm(small(v0)?),
                3 => NewsKind::Tollway(n(v0)?),
                4 => NewsKind::RahadReturns,
                5 => NewsKind::Military(small(v0)?),
                6 => NewsKind::ScienceStation {
                    number: n(v0)?,
                    letter: char::from(small(v1)?),
                },
                7 => NewsKind::MilitaryTarget(a),
                8 => NewsKind::StrongOpponent(a),
                9 => NewsKind::UnitedOffense(a),
                10 => NewsKind::AllQuiet,
                11 => NewsKind::RahadRetiring,
                12 => NewsKind::Reko(small(v0)?),
                13 => NewsKind::Perot,
                14 => NewsKind::Galaxy(small(v0)?),
                15 => NewsKind::StarBankrupt,
                16 => NewsKind::SolarMaster {
                    empire: a,
                    again: v0 != 0,
                    bonus: n(v1)?,
                },
                17 => NewsKind::PlanetMaster {
                    empire: a,
                    again: v0 != 0,
                },
                18 => NewsKind::WeaponsMaster {
                    empire: a,
                    pacts_lost: v0 != 0,
                },
                19 => NewsKind::Interest {
                    change: match v0 {
                        0 => RateChange::Boom,
                        1 => RateChange::Raids,
                        2 => RateChange::Weakening,
                        3 => RateChange::Slightly,
                        4 => RateChange::Rise,
                        x => return Err(bad("news", "v0", x)),
                    },
                    rate: i16::try_from(v1).map_err(|_| bad("news", "v1", v1))?,
                },
                20 => NewsKind::Collapsed(a),
                21 => NewsKind::Erased {
                    empire: a,
                    days: i16::try_from(v0).map_err(|_| bad("news", "v0", v0))?,
                },
                22 => NewsKind::Invasion {
                    attacker: a,
                    victim: b,
                    verb: InvasionVerb::from_code(small(v0)?).ok_or(bad("news", "v0", v0))?,
                },
                23 => NewsKind::Ambush {
                    attacker: a,
                    victim: b,
                },
                24 => NewsKind::OwnNuke(a),
                25 => NewsKind::Nuked {
                    victim: a,
                    attacker: b,
                },
                26 => NewsKind::OwnGas {
                    empire: a,
                    millions: n(v0)?,
                },
                27 => NewsKind::Gassed {
                    attacker: a,
                    victim: b,
                },
                28 => NewsKind::Psionic {
                    victim: a,
                    attacker: b,
                },
                29 => NewsKind::Raid {
                    empire: a,
                    pirate: PirateName {
                        first_word: small(v0)?,
                        second_word: small(v1)?,
                        color: small(v2 & 0xff)?,
                    },
                    won: v2 & 0x100 != 0,
                },
                30 => NewsKind::CaughtInsurgents { by: a, target: b },
                31 => NewsKind::CaughtDissension { by: a, target: b },
                32 => NewsKind::CaughtDemoralize { by: a, target: b },
                33 => NewsKind::CaughtHostages { by: a, target: b },
                34 => NewsKind::CaughtSetUp {
                    by: a,
                    framed: b,
                    target: c,
                },
                35 => NewsKind::CivilWar(a),
                36 => NewsKind::GameReset,
                x => return Err(bad("news", "kind", x)),
            };
            news.push(News {
                day: row.get(0)?,
                time: row.get(1)?,
                kind,
            });
        }
        Ok(news)
    }

    fn load_messages(&self) -> Result<Vec<Message>> {
        let mut statement = self.conn.prepare(
            "SELECT id, sender, from_name, anonymous, public, written, expires, body
             FROM message ORDER BY id",
        )?;
        let mut rows = statement.query([])?;
        let mut ids = Vec::new();
        let mut messages = Vec::new();
        while let Some(row) = rows.next()? {
            ids.push(row.get::<_, i64>(0)?);
            let body: String = row.get(7)?;
            messages.push(Message {
                sender: narrow::<u8>(row, 1, "message", "sender")? as usize,
                from: row.get(2)?,
                anonymous: row.get(3)?,
                public: row.get(4)?,
                written: row.get(5)?,
                expires: row.get(6)?,
                lines: if body.is_empty() {
                    Vec::new()
                } else {
                    body.split('\n').map(str::to_string).collect()
                },
                recipients: Vec::new(),
                dismissed: Vec::new(),
            });
        }
        let index = |id: i64, table| {
            ids.iter()
                .position(|&i| i == id)
                .ok_or_else(|| bad(table, "message", id))
        };
        let mut statement = self
            .conn
            .prepare("SELECT message, slot, intercepted FROM message_recipient ORDER BY rowid")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let i = index(row.get(0)?, "message_recipient")?;
            messages[i].recipients.push(Recipient {
                slot: narrow::<u8>(row, 1, "message_recipient", "slot")? as usize,
                intercepted: row.get(2)?,
            });
        }
        let mut statement = self
            .conn
            .prepare("SELECT message, slot FROM message_dismissed ORDER BY rowid")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let i = index(row.get(0)?, "message_dismissed")?;
            messages[i]
                .dismissed
                .push(narrow::<u8>(row, 1, "message_dismissed", "slot")? as usize);
        }
        Ok(messages)
    }

    fn load_pirates(&self) -> Result<Vec<Pirate>> {
        let mut statement = self.conn.prepare(
            "SELECT number, first_word, second_word, color, last_growth, credits, food,
                 soldiers, fighters, defense_stations, heavy_cruisers, carriers, generals,
                 agents
             FROM pirate ORDER BY number",
        )?;
        let mut rows = statement.query([])?;
        let mut pirates = Vec::new();
        while let Some(row) = rows.next()? {
            let n = |i, column| narrow::<i32>(row, i, "pirate", column);
            pirates.push(Pirate {
                number: narrow::<u8>(row, 0, "pirate", "number")? as usize,
                first_word: narrow(row, 1, "pirate", "first_word")?,
                second_word: narrow(row, 2, "pirate", "second_word")?,
                color: narrow(row, 3, "pirate", "color")?,
                last_growth: row.get(4)?,
                credits: n(5, "credits")?,
                food: n(6, "food")?,
                soldiers: n(7, "soldiers")?,
                fighters: n(8, "fighters")?,
                defense_stations: n(9, "defense_stations")?,
                heavy_cruisers: n(10, "heavy_cruisers")?,
                carriers: n(11, "carriers")?,
                generals: n(12, "generals")?,
                agents: n(13, "agents")?,
                planets: [0; PlanetType::COUNT],
                grudges: [0; MAX_EMPIRES],
            });
        }
        let team = |pirates: &mut Vec<Pirate>, number: i64, table| {
            let index = pirates
                .iter()
                .position(|p| p.number as i64 == number)
                .ok_or_else(|| bad(table, "number", number))?;
            Ok::<usize, StoreError>(index)
        };
        let mut statement = self
            .conn
            .prepare("SELECT number, type, count FROM pirate_planets")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let i = team(&mut pirates, row.get(0)?, "pirate_planets")?;
            let kind = narrow::<u8>(row, 1, "pirate_planets", "type")? as usize;
            let Some(count) = pirates[i].planets.get_mut(kind) else {
                return Err(bad("pirate_planets", "type", kind as i64));
            };
            *count = narrow(row, 2, "pirate_planets", "count")?;
        }
        let mut statement = self
            .conn
            .prepare("SELECT number, slot, grudge FROM pirate_grudge")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let i = team(&mut pirates, row.get(0)?, "pirate_grudge")?;
            let slot = narrow::<u8>(row, 1, "pirate_grudge", "slot")? as usize;
            let Some(grudge) = pirates[i].grudges.get_mut(slot) else {
                return Err(bad("pirate_grudge", "slot", slot as i64));
            };
            *grudge = narrow(row, 2, "pirate_grudge", "grudge")?;
        }
        Ok(pirates)
    }

    fn load_missions(&self) -> Result<Vec<Mission>> {
        let mut statement = self.conn.prepare(
            "SELECT sender, target, operation, framed, success FROM mission ORDER BY id",
        )?;
        let mut rows = statement.query([])?;
        let mut missions = Vec::new();
        while let Some(row) = rows.next()? {
            let code = narrow::<u8>(row, 2, "mission", "operation")?;
            let framed: Option<i64> = row.get(3)?;
            missions.push(Mission {
                sender: narrow::<u8>(row, 0, "mission", "sender")? as usize,
                target: narrow::<u8>(row, 1, "mission", "target")? as usize,
                operation: Operation::from_code(code).ok_or(bad(
                    "mission",
                    "operation",
                    code.into(),
                ))?,
                framed: framed.map(|f| f as usize),
                success: row.get::<_, i64>(4)? != 0,
            });
        }
        Ok(missions)
    }

    fn load_deals(&self) -> Result<Vec<Deal>> {
        let mut statement = self.conn.prepare("SELECT * FROM deal ORDER BY id")?;
        let mut rows = statement.query([])?;
        let mut deals = Vec::new();
        while let Some(row) = rows.next()? {
            let goods = |side: &str| -> Result<Goods> {
                let n = |item: &str| -> Result<i32> {
                    let column = format!("{side}_{item}");
                    let value: i64 = row.get(column.as_str())?;
                    i32::try_from(value).map_err(|_| bad("deal", "goods", value))
                };
                Ok(Goods {
                    soldiers: n("soldiers")?,
                    fighters: n("fighters")?,
                    heavy_cruisers: n("heavy_cruisers")?,
                    generals: n("generals")?,
                    carriers: n("carriers")?,
                    credits: n("credits")?,
                    food: n("food")?,
                    agents: n("agents")?,
                })
            };
            let status = narrow_by_name::<u8>(row, "deal", "status")?;
            deals.push(Deal {
                sender: narrow_by_name::<u8>(row, "deal", "sender")? as usize,
                receiver: narrow_by_name::<u8>(row, "deal", "receiver")? as usize,
                status: match status {
                    0 => Status::Pending,
                    1 => Status::Accepted,
                    2 => Status::Rejected,
                    3 => Status::Returned,
                    _ => return Err(bad("deal", "status", status.into())),
                },
                offer: goods("offer")?,
                demand: goods("demand")?,
                days_left: narrow_by_name(row, "deal", "days_left")?,
            });
        }
        Ok(deals)
    }

    fn load_notices(&self) -> Result<Vec<Notice>> {
        let mut statement = self.conn.prepare(
            "SELECT recipient, time, kind, sender, v0, v1, v2, v3, v4, v5, v6
             FROM notice ORDER BY id",
        )?;
        let mut rows = statement.query([])?;
        let mut notices = Vec::new();
        while let Some(row) = rows.next()? {
            let kind = narrow::<u8>(row, 2, "notice", "kind")?;
            let sender: Option<i64> = row.get(3)?;
            let sender = sender
                .map(|s| usize::try_from(s).map_err(|_| bad("notice", "sender", s)))
                .transpose()?;
            let v = |i: usize| -> Result<i32> { narrow(row, 4 + i, "notice", "value") };
            let from = || sender.ok_or(bad("notice", "sender", -1));
            let operation = |code: i32| {
                u8::try_from(code)
                    .ok()
                    .and_then(Operation::from_code)
                    .ok_or(bad("notice", "operation", code.into()))
            };
            // -1 = none.
            let slot = |value: i32| usize::try_from(value).ok();
            let kind = match kind {
                0 => NoticeKind::BondPayoff {
                    credits: v(0)?,
                    assets_sold: v(1)? != 0,
                },
                1 => NoticeKind::Invaded {
                    by: from()?,
                    score: v(0)?,
                    planets: v(1)?,
                    credits: v(2)?,
                    soldiers: v(3)?,
                    defense_stations: v(4)?,
                    heavy_cruisers: v(5)?,
                    light_cruisers: v(6)?,
                },
                2 => NoticeKind::AllyDefended {
                    ally: from()?,
                    attacker: usize::try_from(v(0)?).map_err(|_| bad("notice", "v0", -1))?,
                    soldiers: v(1)?,
                    heavy_cruisers: v(2)?,
                },
                3 => NoticeKind::Ambushed {
                    by: sender,
                    soldiers: v(0)?,
                },
                4 => NoticeKind::Nuked {
                    by: from()?,
                    planets: v(0)?,
                },
                5 => NoticeKind::Gassed {
                    by: from()?,
                    killed: v(0)?,
                    sabotaged: v(1)? != 0,
                },
                6 => NoticeKind::Psionic { by: from()? },
                7 => NoticeKind::CovertCaught {
                    by: from()?,
                    operation: operation(v(0)?)?,
                    framed: slot(v(1)?),
                },
                8 => NoticeKind::FoodBombed { megatons: v(0)? },
                10 => NoticeKind::InterceptCaught { by: from()? },
                11 => NoticeKind::BribeCaught { by: from()? },
                9 => NoticeKind::MissionResult {
                    target: from()?,
                    operation: operation(v(0)?)?,
                    amount: v(1)?,
                    success: v(2)? != 0,
                    framed: slot(v(3)?),
                },
                _ => return Err(bad("notice", "kind", kind.into())),
            };
            notices.push(Notice {
                recipient: narrow::<u8>(row, 0, "notice", "recipient")? as usize,
                time: row.get(1)?,
                kind,
            });
        }
        Ok(notices)
    }

    fn load_planets(&self, empire: &mut Empire) -> Result<()> {
        let mut statement = self.conn.prepare(
            "SELECT type, count, base_production, current_production, civil_war_plan
             FROM empire_planets WHERE slot = ?1",
        )?;
        let mut rows = statement.query([empire.number as i64])?;
        while let Some(row) = rows.next()? {
            let index = narrow::<u8>(row, 0, "empire_planets", "type")? as usize;
            let Some(&planet_type) = PlanetType::ALL.get(index) else {
                return Err(bad("empire_planets", "type", index as i64));
            };
            let group = &mut empire.planets[planet_type];
            group.count = narrow(row, 1, "empire_planets", "count")?;
            group.base_production = narrow(row, 2, "empire_planets", "base_production")?;
            group.current_production = narrow(row, 3, "empire_planets", "current_production")?;
            empire.turn_state.civil_war_plan[index] =
                narrow(row, 4, "empire_planets", "civil_war_plan")?;
        }
        Ok(())
    }

    fn load_treaties(&self, empire: &mut Empire) -> Result<()> {
        let mut statement = self.conn.prepare(
            "SELECT other, days_left, kind, pending, cruisers_percent, soldiers_percent
             FROM empire_treaty WHERE slot = ?1",
        )?;
        let mut rows = statement.query([empire.number as i64])?;
        while let Some(row) = rows.next()? {
            let other = narrow::<u8>(row, 0, "empire_treaty", "other")? as usize;
            let kind = narrow::<u8>(row, 2, "empire_treaty", "kind")?;
            let pending = narrow::<u8>(row, 3, "empire_treaty", "pending")?;
            let treaty = Treaty {
                days_left: narrow(row, 1, "empire_treaty", "days_left")?,
                kind: TreatyKind::from_code(kind).ok_or(bad(
                    "empire_treaty",
                    "kind",
                    kind.into(),
                ))?,
                pending: PendingAction::from_code(pending).ok_or(bad(
                    "empire_treaty",
                    "pending",
                    pending.into(),
                ))?,
                cruisers_percent: narrow(row, 4, "empire_treaty", "cruisers_percent")?,
                soldiers_percent: narrow(row, 5, "empire_treaty", "soldiers_percent")?,
            };
            let Some(entry) = empire.treaties.get_mut(other) else {
                return Err(bad("empire_treaty", "other", other as i64));
            };
            *entry = treaty;
        }
        Ok(())
    }
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > SCHEMA_VERSION {
        return Err(StoreError::SchemaTooNew {
            found: version,
            supported: SCHEMA_VERSION,
        });
    }
    if version == SCHEMA_VERSION {
        return Ok(());
    }
    let tx = conn.transaction()?;
    for script in &MIGRATIONS[version as usize..] {
        tx.execute_batch(script)?;
    }
    tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    tx.commit()?;
    Ok(())
}

fn save_bonds(tx: &Transaction, bonds: &[Bond]) -> Result<()> {
    tx.execute("DELETE FROM bond", [])?;
    for bond in bonds {
        let (kind, issuer): (i64, Option<i64>) = match bond.issuer {
            Issuer::Treasury => (0, None),
            Issuer::Empire(slot) => (1, Some(slot as i64)),
            Issuer::Gone => (2, None),
            Issuer::Settled => (3, None),
        };
        tx.execute(
            "INSERT INTO bond (holder, issuer_kind, issuer, name, count, payout, due_time, due_turn)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                bond.holder as i64,
                kind,
                issuer,
                bond.name,
                bond.count,
                bond.payout,
                bond.due_time,
                bond.due_turn
            ],
        )?;
    }
    Ok(())
}

fn save_news(tx: &Transaction, news: &[News]) -> Result<()> {
    tx.execute("DELETE FROM news", [])?;
    for item in news {
        let none = String::new;
        let (code, a, b, c, v): (i64, String, String, String, [i64; 3]) = match &item.kind {
            NewsKind::Masthead(p) => (0, none(), none(), none(), [p.code().into(), 0, 0]),
            NewsKind::Crops(n) => (1, none(), none(), none(), [(*n).into(), 0, 0]),
            NewsKind::Farm(n) => (2, none(), none(), none(), [(*n).into(), 0, 0]),
            NewsKind::Tollway(n) => (3, none(), none(), none(), [(*n).into(), 0, 0]),
            NewsKind::RahadReturns => (4, none(), none(), none(), [0; 3]),
            NewsKind::Military(n) => (5, none(), none(), none(), [(*n).into(), 0, 0]),
            NewsKind::ScienceStation { number, letter } => (
                6,
                none(),
                none(),
                none(),
                [(*number).into(), *letter as i64, 0],
            ),
            NewsKind::MilitaryTarget(e) => (7, e.clone(), none(), none(), [0; 3]),
            NewsKind::StrongOpponent(e) => (8, e.clone(), none(), none(), [0; 3]),
            NewsKind::UnitedOffense(e) => (9, e.clone(), none(), none(), [0; 3]),
            NewsKind::AllQuiet => (10, none(), none(), none(), [0; 3]),
            NewsKind::RahadRetiring => (11, none(), none(), none(), [0; 3]),
            NewsKind::Reko(n) => (12, none(), none(), none(), [(*n).into(), 0, 0]),
            NewsKind::Perot => (13, none(), none(), none(), [0; 3]),
            NewsKind::Galaxy(n) => (14, none(), none(), none(), [(*n).into(), 0, 0]),
            NewsKind::StarBankrupt => (15, none(), none(), none(), [0; 3]),
            NewsKind::SolarMaster {
                empire,
                again,
                bonus,
            } => (
                16,
                empire.clone(),
                none(),
                none(),
                [(*again).into(), (*bonus).into(), 0],
            ),
            NewsKind::PlanetMaster { empire, again } => {
                (17, empire.clone(), none(), none(), [(*again).into(), 0, 0])
            }
            NewsKind::WeaponsMaster { empire, pacts_lost } => (
                18,
                empire.clone(),
                none(),
                none(),
                [(*pacts_lost).into(), 0, 0],
            ),
            NewsKind::Interest { change, rate } => {
                let change = match change {
                    RateChange::Boom => 0,
                    RateChange::Raids => 1,
                    RateChange::Weakening => 2,
                    RateChange::Slightly => 3,
                    RateChange::Rise => 4,
                };
                (19, none(), none(), none(), [change, (*rate).into(), 0])
            }
            NewsKind::Collapsed(e) => (20, e.clone(), none(), none(), [0; 3]),
            NewsKind::Erased { empire, days } => {
                (21, empire.clone(), none(), none(), [(*days).into(), 0, 0])
            }
            NewsKind::Invasion {
                attacker,
                victim,
                verb,
            } => (
                22,
                attacker.clone(),
                victim.clone(),
                none(),
                [verb.code().into(), 0, 0],
            ),
            NewsKind::Ambush { attacker, victim } => {
                (23, attacker.clone(), victim.clone(), none(), [0; 3])
            }
            NewsKind::OwnNuke(e) => (24, e.clone(), none(), none(), [0; 3]),
            NewsKind::Nuked { victim, attacker } => {
                (25, victim.clone(), attacker.clone(), none(), [0; 3])
            }
            NewsKind::OwnGas { empire, millions } => (
                26,
                empire.clone(),
                none(),
                none(),
                [(*millions).into(), 0, 0],
            ),
            NewsKind::Gassed { attacker, victim } => {
                (27, attacker.clone(), victim.clone(), none(), [0; 3])
            }
            NewsKind::Psionic { victim, attacker } => {
                (28, victim.clone(), attacker.clone(), none(), [0; 3])
            }
            NewsKind::Raid {
                empire,
                pirate,
                won,
            } => (
                29,
                empire.clone(),
                none(),
                none(),
                [
                    pirate.first_word.into(),
                    pirate.second_word.into(),
                    i64::from(pirate.color) | i64::from(*won) << 8,
                ],
            ),
            NewsKind::CaughtInsurgents { by, target } => {
                (30, by.clone(), target.clone(), none(), [0; 3])
            }
            NewsKind::CaughtDissension { by, target } => {
                (31, by.clone(), target.clone(), none(), [0; 3])
            }
            NewsKind::CaughtDemoralize { by, target } => {
                (32, by.clone(), target.clone(), none(), [0; 3])
            }
            NewsKind::CaughtHostages { by, target } => {
                (33, by.clone(), target.clone(), none(), [0; 3])
            }
            NewsKind::CaughtSetUp { by, framed, target } => {
                (34, by.clone(), framed.clone(), target.clone(), [0; 3])
            }
            NewsKind::CivilWar(e) => (35, e.clone(), none(), none(), [0; 3]),
            NewsKind::GameReset => (36, none(), none(), none(), [0; 3]),
        };
        tx.execute(
            "INSERT INTO news (day, time, kind, a, b, c, v0, v1, v2)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![item.day, item.time, code, a, b, c, v[0], v[1], v[2]],
        )?;
    }
    Ok(())
}

fn save_messages(tx: &Transaction, messages: &[Message]) -> Result<()> {
    // The readers go with their message.
    tx.execute("DELETE FROM message", [])?;
    for (i, m) in messages.iter().enumerate() {
        let id = i as i64 + 1;
        tx.execute(
            "INSERT INTO message (id, sender, from_name, anonymous, public, written, expires, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                m.sender as i64,
                m.from,
                m.anonymous,
                m.public,
                m.written,
                m.expires,
                m.lines.join("\n")
            ],
        )?;
        for r in &m.recipients {
            tx.execute(
                "INSERT INTO message_recipient (message, slot, intercepted) VALUES (?1, ?2, ?3)",
                params![id, r.slot as i64, r.intercepted],
            )?;
        }
        for &slot in &m.dismissed {
            tx.execute(
                "INSERT INTO message_dismissed (message, slot) VALUES (?1, ?2)",
                params![id, slot as i64],
            )?;
        }
    }
    Ok(())
}

fn save_pirates(tx: &Transaction, pirates: &[Pirate]) -> Result<()> {
    // The planets and grudges go with their team.
    tx.execute("DELETE FROM pirate", [])?;
    for p in pirates {
        tx.execute(
            "INSERT INTO pirate (number, first_word, second_word, color, last_growth, credits,
                 food, soldiers, fighters, defense_stations, heavy_cruisers, carriers,
                 generals, agents)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                p.number as i64,
                p.first_word,
                p.second_word,
                p.color,
                p.last_growth,
                p.credits,
                p.food,
                p.soldiers,
                p.fighters,
                p.defense_stations,
                p.heavy_cruisers,
                p.carriers,
                p.generals,
                p.agents
            ],
        )?;
        for (kind, &count) in p.planets.iter().enumerate().filter(|(_, c)| **c != 0) {
            tx.execute(
                "INSERT INTO pirate_planets (number, type, count) VALUES (?1, ?2, ?3)",
                params![p.number as i64, kind as i64, count],
            )?;
        }
        for (slot, &grudge) in p.grudges.iter().enumerate().filter(|(_, g)| **g != 0) {
            tx.execute(
                "INSERT INTO pirate_grudge (number, slot, grudge) VALUES (?1, ?2, ?3)",
                params![p.number as i64, slot as i64, grudge],
            )?;
        }
    }
    Ok(())
}

fn save_missions(tx: &Transaction, missions: &[Mission]) -> Result<()> {
    tx.execute("DELETE FROM mission", [])?;
    for m in missions {
        tx.execute(
            "INSERT INTO mission (sender, target, operation, framed, success)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                m.sender as i64,
                m.target as i64,
                m.operation.code(),
                m.framed.map(|f| f as i64),
                m.success
            ],
        )?;
    }
    Ok(())
}

fn save_deals(tx: &Transaction, deals: &[Deal]) -> Result<()> {
    tx.execute("DELETE FROM deal", [])?;
    for deal in deals {
        let status: i64 = match deal.status {
            Status::Pending => 0,
            Status::Accepted => 1,
            Status::Rejected => 2,
            Status::Returned => 3,
        };
        let (o, d) = (&deal.offer, &deal.demand);
        tx.execute(
            "INSERT INTO deal (sender, receiver, status, days_left,
                 offer_soldiers, offer_fighters, offer_heavy_cruisers, offer_generals,
                 offer_carriers, offer_credits, offer_food, offer_agents,
                 demand_soldiers, demand_fighters, demand_heavy_cruisers, demand_generals,
                 demand_carriers, demand_credits, demand_food, demand_agents)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                 ?17, ?18, ?19, ?20)",
            params![
                deal.sender as i64,
                deal.receiver as i64,
                status,
                deal.days_left,
                o.soldiers,
                o.fighters,
                o.heavy_cruisers,
                o.generals,
                o.carriers,
                o.credits,
                o.food,
                o.agents,
                d.soldiers,
                d.fighters,
                d.heavy_cruisers,
                d.generals,
                d.carriers,
                d.credits,
                d.food,
                d.agents
            ],
        )?;
    }
    Ok(())
}

fn save_notices(tx: &Transaction, notices: &[Notice]) -> Result<()> {
    tx.execute("DELETE FROM notice", [])?;
    // -1 = none.
    let slot = |s: Option<usize>| s.map_or(-1, |s| s as i32);
    for notice in notices {
        // kind, sender, values
        let (kind, sender, v): (i64, Option<usize>, [i32; 7]) = match notice.kind {
            NoticeKind::BondPayoff {
                credits,
                assets_sold,
            } => (0, None, [credits, assets_sold.into(), 0, 0, 0, 0, 0]),
            NoticeKind::Invaded {
                by,
                score,
                planets,
                credits,
                soldiers,
                defense_stations,
                heavy_cruisers,
                light_cruisers,
            } => (
                1,
                Some(by),
                [
                    score,
                    planets,
                    credits,
                    soldiers,
                    defense_stations,
                    heavy_cruisers,
                    light_cruisers,
                ],
            ),
            NoticeKind::AllyDefended {
                ally,
                attacker,
                soldiers,
                heavy_cruisers,
            } => (
                2,
                Some(ally),
                [attacker as i32, soldiers, heavy_cruisers, 0, 0, 0, 0],
            ),
            NoticeKind::Ambushed { by, soldiers } => (3, by, [soldiers, 0, 0, 0, 0, 0, 0]),
            NoticeKind::Nuked { by, planets } => (4, Some(by), [planets, 0, 0, 0, 0, 0, 0]),
            NoticeKind::Gassed {
                by,
                killed,
                sabotaged,
            } => (5, Some(by), [killed, sabotaged.into(), 0, 0, 0, 0, 0]),
            NoticeKind::Psionic { by } => (6, Some(by), [0; 7]),
            NoticeKind::CovertCaught {
                by,
                operation,
                framed,
            } => (
                7,
                Some(by),
                [operation.code().into(), slot(framed), 0, 0, 0, 0, 0],
            ),
            NoticeKind::FoodBombed { megatons } => (8, None, [megatons, 0, 0, 0, 0, 0, 0]),
            NoticeKind::InterceptCaught { by } => (10, Some(by), [0; 7]),
            NoticeKind::BribeCaught { by } => (11, Some(by), [0; 7]),
            NoticeKind::MissionResult {
                target,
                operation,
                framed,
                success,
                amount,
            } => (
                9,
                Some(target),
                [
                    operation.code().into(),
                    amount,
                    success.into(),
                    slot(framed),
                    0,
                    0,
                    0,
                ],
            ),
        };
        tx.execute(
            "INSERT INTO notice (recipient, time, kind, sender, v0, v1, v2, v3, v4, v5, v6)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                notice.recipient as i64,
                notice.time,
                kind,
                sender.map(|s| s as i64),
                v[0],
                v[1],
                v[2],
                v[3],
                v[4],
                v[5],
                v[6]
            ],
        )?;
    }
    Ok(())
}

fn bad(table: &'static str, column: &'static str, value: i64) -> StoreError {
    StoreError::BadValue {
        table,
        column,
        value,
    }
}

/// Reads an integer column into a field of a narrower type.
fn narrow<T: TryFrom<i64>>(
    row: &Row,
    index: usize,
    table: &'static str,
    column: &'static str,
) -> Result<T> {
    let value: i64 = row.get(index)?;
    T::try_from(value).map_err(|_| bad(table, column, value))
}

fn narrow_by_name<T: TryFrom<i64>>(
    row: &Row,
    table: &'static str,
    column: &'static str,
) -> Result<T> {
    let value: i64 = row.get(column)?;
    T::try_from(value).map_err(|_| bad(table, column, value))
}

fn read_galaxy(row: &Row) -> rusqlite::Result<Result<Galaxy>> {
    let read = || -> Result<Galaxy> {
        let get = |column| narrow_by_name::<i64>(row, "galaxy", column);
        Ok(Galaxy {
            name: row.get("name")?,
            settings: GalaxySettings {
                inflation: get("inflation")? != 0,
                days_per_interval: narrow_by_name(row, "galaxy", "days_per_interval")?,
                turns_per_interval: narrow_by_name(row, "galaxy", "turns_per_interval")?,
                protection_turns: narrow_by_name(row, "galaxy", "protection_turns")?,
                galactic_tax_rate: narrow_by_name(row, "galaxy", "galactic_tax_rate")?,
                planets_per_turn: narrow_by_name(row, "galaxy", "planets_per_turn")?,
                regeneration_seconds: narrow_by_name(row, "galaxy", "regeneration_seconds")?,
            },
            started: get("started")?,
            last_daily: get("last_daily")?,
            last_hourly: get("last_hourly")?,
            last_regeneration: get("last_regeneration")?,
            food_market: narrow_by_name(row, "galaxy", "food_market")?,
            planets_market: narrow_by_name(row, "galaxy", "planets_market")?,
            coordinator_treasury: narrow_by_name(row, "galaxy", "coordinator_treasury")?,
            interest_rate: narrow_by_name(row, "galaxy", "interest_rate")?,
            solar_master: slot_or_none(row, "solar_master")?,
            planet_master: slot_or_none(row, "planet_master")?,
            weapons_master: slot_or_none(row, "weapons_master")?,
            lottery_tickets: narrow_by_name(row, "galaxy", "lottery_tickets")?,
            lottery_winner: slot_or_none(row, "lottery_winner")?,
            lottery_prize: narrow_by_name(row, "galaxy", "lottery_prize")?,
            nuclear_power: narrow_by_name(row, "galaxy", "nuclear_power")?,
            nuclear_divisor: narrow_by_name(row, "galaxy", "nuclear_divisor")?,
            psionic_price: narrow_by_name(row, "galaxy", "psionic_price")?,
            newspaper: Paper::from_code(narrow_by_name(row, "galaxy", "newspaper")?),
            news_day: get("news_day")?,
        })
    };
    Ok(read())
}

/// An empire slot that may be absent (NULL).
fn slot_or_none(row: &Row, column: &'static str) -> Result<Option<usize>> {
    let value: Option<i64> = row.get(column)?;
    value
        .map(|v| usize::try_from(v).map_err(|_| bad("galaxy", column, v)))
        .transpose()
}

fn save_galaxy(tx: &Transaction, g: &Galaxy) -> Result<()> {
    let s = &g.settings;
    tx.execute(
        "INSERT INTO galaxy (id, name, inflation, days_per_interval, turns_per_interval,
             protection_turns, galactic_tax_rate, planets_per_turn, regeneration_seconds,
             started, last_daily, last_hourly, last_regeneration, food_market,
             planets_market, coordinator_treasury, interest_rate, solar_master,
             planet_master, weapons_master, lottery_tickets, lottery_winner, lottery_prize,
             nuclear_power, nuclear_divisor, psionic_price, newspaper, news_day)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
             ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)
         ON CONFLICT (id) DO UPDATE SET
             name = excluded.name, inflation = excluded.inflation,
             days_per_interval = excluded.days_per_interval,
             turns_per_interval = excluded.turns_per_interval,
             protection_turns = excluded.protection_turns,
             galactic_tax_rate = excluded.galactic_tax_rate,
             planets_per_turn = excluded.planets_per_turn,
             regeneration_seconds = excluded.regeneration_seconds,
             started = excluded.started, last_daily = excluded.last_daily,
             last_hourly = excluded.last_hourly, last_regeneration = excluded.last_regeneration,
             food_market = excluded.food_market, planets_market = excluded.planets_market,
             coordinator_treasury = excluded.coordinator_treasury,
             interest_rate = excluded.interest_rate,
             solar_master = excluded.solar_master, planet_master = excluded.planet_master,
             weapons_master = excluded.weapons_master,
             lottery_tickets = excluded.lottery_tickets,
             lottery_winner = excluded.lottery_winner, lottery_prize = excluded.lottery_prize,
             nuclear_power = excluded.nuclear_power,
             nuclear_divisor = excluded.nuclear_divisor,
             psionic_price = excluded.psionic_price,
             newspaper = excluded.newspaper, news_day = excluded.news_day",
        params![
            g.name,
            s.inflation,
            s.days_per_interval,
            s.turns_per_interval,
            s.protection_turns,
            s.galactic_tax_rate,
            s.planets_per_turn,
            s.regeneration_seconds,
            g.started,
            g.last_daily,
            g.last_hourly,
            g.last_regeneration,
            g.food_market,
            g.planets_market,
            g.coordinator_treasury,
            g.interest_rate,
            g.solar_master.map(|s| s as i64),
            g.planet_master.map(|s| s as i64),
            g.weapons_master.map(|s| s as i64),
            g.lottery_tickets,
            g.lottery_winner.map(|s| s as i64),
            g.lottery_prize,
            g.nuclear_power,
            g.nuclear_divisor,
            g.psionic_price,
            g.newspaper.code(),
            g.news_day,
        ],
    )?;
    Ok(())
}

/// The empire columns after `slot`, in table order.
const EMPIRE_COLUMNS: [&str; 63] = [
    "name",
    "owner",
    "created",
    "last_played",
    "soldiers",
    "fighters",
    "defense_stations",
    "heavy_cruisers",
    "carriers",
    "generals",
    "light_cruisers",
    "agents",
    "goods_in_transit",
    "army_effectiveness",
    "command_ship",
    "score",
    "money",
    "population",
    "pollution",
    "food",
    "violence",
    "turn",
    "turns_used",
    "turns_per_interval",
    "next_allowance",
    "bank",
    "loan_payment",
    "tax_rate",
    "draft_rate",
    "coordinator_favor",
    "efficiency",
    "taxable_income",
    "research",
    "supply_soldiers",
    "supply_fighters",
    "supply_defense_stations",
    "supply_heavy_cruisers",
    "supply_carriers",
    "supply_generals",
    "inactive_days_left",
    "turn_step",
    "planned_civil_war",
    "insurgents",
    "army_shortfall",
    "effectiveness_change",
    "effectiveness_after_pay",
    "insurgent_strength",
    "planets_bought",
    "bond_name",
    "bond_outstanding",
    "bond_max_outstanding",
    "bond_price",
    "bond_payout",
    "bond_hours",
    "bond_turns",
    "tournament_points",
    "lottery_tickets",
    "weapons",
    "attacks",
    "covert_done",
    "last_news",
    "intercepts",
    "bribed",
];

fn save_empire(tx: &Transaction, e: &Empire) -> Result<()> {
    let t = &e.turn_state;
    let intercepts = e.intercepts.to_vec();
    let covert_done: Vec<u8> = e.covert_done.iter().flat_map(|s| s.to_le_bytes()).collect();
    let values: [&dyn rusqlite::ToSql; 63] = [
        &e.name,
        &e.owner,
        &e.created,
        &e.last_played,
        &e.soldiers,
        &e.fighters,
        &e.defense_stations,
        &e.heavy_cruisers,
        &e.carriers,
        &e.generals,
        &e.light_cruisers,
        &e.agents,
        &e.goods_in_transit,
        &e.army_effectiveness,
        &e.command_ship,
        &e.score,
        &e.money,
        &e.population,
        &e.pollution,
        &e.food,
        &e.violence,
        &e.turn,
        &e.turns_used,
        &e.turns_per_interval,
        &e.next_allowance,
        &e.bank,
        &e.loan_payment,
        &e.tax_rate,
        &e.draft_rate,
        &e.coordinator_favor,
        &e.efficiency,
        &e.taxable_income,
        &e.research,
        &e.supply.soldiers,
        &e.supply.fighters,
        &e.supply.defense_stations,
        &e.supply.heavy_cruisers,
        &e.supply.carriers,
        &e.supply.generals,
        &e.inactive_days_left,
        &e.turn_step.code(),
        &t.planned_civil_war,
        &t.insurgents,
        &t.army_shortfall,
        &t.effectiveness_change,
        &t.effectiveness_after_pay,
        &t.insurgent_strength,
        &t.planets_bought,
        &e.bonds.name,
        &e.bonds.outstanding,
        &e.bonds.max_outstanding,
        &e.bonds.price,
        &e.bonds.payout,
        &e.bonds.hours,
        &e.bonds.turns,
        &e.tournament_points,
        &e.lottery_tickets,
        &e.weapons,
        &e.attacks,
        &covert_done,
        &e.last_news,
        &intercepts,
        &e.bribed,
    ];
    let slot = e.number as i64;
    let mut sql = String::from("INSERT INTO empire (slot");
    for column in EMPIRE_COLUMNS {
        sql += ", ";
        sql += column;
    }
    sql += ") VALUES (?1";
    for i in 0..EMPIRE_COLUMNS.len() {
        sql += &format!(", ?{}", i + 2);
    }
    // An upsert, not a REPLACE: a REPLACE would delete the planets and
    // treaties through the cascade.
    sql += ") ON CONFLICT (slot) DO UPDATE SET ";
    for (i, column) in EMPIRE_COLUMNS.iter().enumerate() {
        if i > 0 {
            sql += ", ";
        }
        sql += &format!("{column} = excluded.{column}");
    }
    let mut all: Vec<&dyn rusqlite::ToSql> = vec![&slot];
    all.extend_from_slice(&values);
    tx.execute(&sql, all.as_slice())?;

    for (i, (_, group)) in e.planets.iter().enumerate() {
        tx.execute(
            "INSERT INTO empire_planets
                 (slot, type, count, base_production, current_production, civil_war_plan)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (slot, type) DO UPDATE SET
                 count = excluded.count, base_production = excluded.base_production,
                 current_production = excluded.current_production,
                 civil_war_plan = excluded.civil_war_plan",
            params![
                slot,
                i as i64,
                group.count,
                group.base_production,
                group.current_production,
                t.civil_war_plan[i]
            ],
        )?;
    }

    tx.execute("DELETE FROM empire_treaty WHERE slot = ?1", [slot])?;
    for (other, treaty) in e.treaties.iter().enumerate() {
        if *treaty == Treaty::default() {
            continue;
        }
        tx.execute(
            "INSERT INTO empire_treaty
                 (slot, other, days_left, kind, pending, cruisers_percent, soldiers_percent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                slot,
                other as i64,
                treaty.days_left,
                treaty.kind.code(),
                treaty.pending.code(),
                treaty.cruisers_percent,
                treaty.soldiers_percent
            ],
        )?;
    }
    Ok(())
}

fn read_empire(row: &Row) -> Result<Empire> {
    let n = |column| narrow_by_name::<i32>(row, "empire", column);
    let n16 = |column| narrow_by_name::<i16>(row, "empire", column);
    let n8 = |column| narrow_by_name::<i8>(row, "empire", column);
    let flag = |column| narrow_by_name::<i64>(row, "empire", column).map(|v| v != 0);
    let number = narrow_by_name::<u8>(row, "empire", "slot")? as usize;
    let step = narrow_by_name::<u8>(row, "empire", "turn_step")?;
    let mut empire = Empire::new(number, &GalaxySettings::default(), 0);
    empire.name = row.get("name")?;
    empire.owner = row.get("owner")?;
    empire.created = narrow_by_name(row, "empire", "created")?;
    empire.last_played = narrow_by_name(row, "empire", "last_played")?;
    empire.soldiers = n("soldiers")?;
    empire.fighters = n("fighters")?;
    empire.defense_stations = n("defense_stations")?;
    empire.heavy_cruisers = n("heavy_cruisers")?;
    empire.carriers = n("carriers")?;
    empire.generals = n("generals")?;
    empire.light_cruisers = n("light_cruisers")?;
    empire.agents = n("agents")?;
    empire.goods_in_transit = n("goods_in_transit")?;
    empire.army_effectiveness = n8("army_effectiveness")?;
    empire.command_ship = n8("command_ship")?;
    empire.score = n("score")?;
    empire.money = n("money")?;
    empire.population = n("population")?;
    empire.pollution = n("pollution")?;
    empire.food = n("food")?;
    empire.violence = n16("violence")?;
    empire.turn = n16("turn")?;
    empire.turns_used = n16("turns_used")?;
    empire.turns_per_interval = n16("turns_per_interval")?;
    empire.next_allowance = n16("next_allowance")?;
    empire.bank = n("bank")?;
    empire.loan_payment = n("loan_payment")?;
    empire.tax_rate = n8("tax_rate")?;
    empire.draft_rate = n8("draft_rate")?;
    empire.coordinator_favor = n("coordinator_favor")?;
    empire.efficiency = n("efficiency")?;
    empire.taxable_income = n("taxable_income")?;
    empire.research = n("research")?;
    empire.supply = SupplyAllocation {
        soldiers: n8("supply_soldiers")?,
        fighters: n8("supply_fighters")?,
        defense_stations: n8("supply_defense_stations")?,
        heavy_cruisers: n8("supply_heavy_cruisers")?,
        carriers: n8("supply_carriers")?,
        generals: n8("supply_generals")?,
    };
    empire.inactive_days_left = n16("inactive_days_left")?;
    empire.turn_step = TurnStep::from_code(step).ok_or(bad("empire", "turn_step", step.into()))?;
    empire.turn_state = TurnState {
        planned_civil_war: flag("planned_civil_war")?,
        insurgents: flag("insurgents")?,
        army_shortfall: flag("army_shortfall")?,
        effectiveness_change: n8("effectiveness_change")?,
        effectiveness_after_pay: n8("effectiveness_after_pay")?,
        civil_war_plan: [0; PlanetType::COUNT],
        insurgent_strength: n("insurgent_strength")?,
        planets_bought: n("planets_bought")?,
    };
    empire.tournament_points = n("tournament_points")?;
    empire.lottery_tickets = n("lottery_tickets")?;
    empire.weapons = narrow_by_name(row, "empire", "weapons")?;
    empire.attacks = n16("attacks")?;
    empire.bribed = narrow_by_name(row, "empire", "bribed")?;
    empire.last_news = row.get("last_news")?;
    let covert_done: Vec<u8> = row.get("covert_done")?;
    // Saved before the sets: none recorded.
    if !covert_done.is_empty() {
        if covert_done.len() != 4 * empire.covert_done.len() {
            return Err(bad("empire", "covert_done", covert_done.len() as i64));
        }
        for (set, bytes) in empire.covert_done.iter_mut().zip(covert_done.chunks(4)) {
            *set = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
    }
    let intercepts: Vec<u8> = row.get("intercepts")?;
    // Saved before the messages: no spy planted.
    if !intercepts.is_empty() {
        empire.intercepts = intercepts
            .try_into()
            .map_err(|v: Vec<u8>| bad("empire", "intercepts", v.len() as i64))?;
    }
    empire.bonds = BondOffer {
        name: row.get("bond_name")?,
        outstanding: n16("bond_outstanding")?,
        max_outstanding: n16("bond_max_outstanding")?,
        price: n("bond_price")?,
        payout: n("bond_payout")?,
        hours: n16("bond_hours")?,
        turns: n16("bond_turns")?,
    };
    Ok(empire)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sre_core::rng::Rng;
    use sre_core::treaty::TreatyKind;

    fn galaxy() -> Galaxy {
        Galaxy::new(
            "Large Magellanic Cloud".into(),
            GalaxySettings::default(),
            70_000,
            100,
            1_000,
        )
    }

    /// An empire with every field away from its default.
    fn busy_empire(slot: usize) -> Empire {
        let mut e = Empire::new(slot, &GalaxySettings::default(), 500);
        e.name = format!("Empire {slot}");
        e.owner = format!("user{slot}");
        e.last_played = 4_000_000_000; // past 2038
        e.soldiers = 1;
        e.fighters = 2;
        e.defense_stations = 3;
        e.heavy_cruisers = 4;
        e.carriers = 5;
        e.generals = 6;
        e.light_cruisers = 7;
        e.agents = 8;
        e.goods_in_transit = 9;
        e.army_effectiveness = 81;
        e.command_ship = 15;
        e.score = 1092;
        e.money = -2_000_000_000;
        e.population = 2_000_000_000;
        e.pollution = 214;
        e.food = 2036;
        e.violence = 3;
        e.turn = -15;
        e.turns_used = 2;
        e.turns_per_interval = 6;
        e.next_allowance = -10;
        e.bank = -500;
        e.loan_payment = 77;
        e.tax_rate = 40;
        e.draft_rate = 9;
        e.coordinator_favor = -4;
        e.efficiency = 1090;
        e.taxable_income = 625;
        e.research = 99_999;
        e.supply.carriers = 30;
        e.bonds = BondOffer {
            name: format!("Empire {slot} Bonds"),
            outstanding: 3,
            max_outstanding: 10,
            price: 8_500,
            payout: 10_000,
            hours: 2,
            turns: 12,
        };
        e.inactive_days_left = 9;
        e.tournament_points = 17;
        e.lottery_tickets = 40;
        e.weapons = 0b1011;
        e.attacks = 2;
        e.turn_step = TurnStep::BillPaid;
        e.turn_state = TurnState {
            planned_civil_war: true,
            insurgents: true,
            army_shortfall: true,
            effectiveness_change: -39,
            effectiveness_after_pay: -5,
            civil_war_plan: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            insurgent_strength: 15,
            planets_bought: 57,
        };
        e.planets[PlanetType::Ore].count = 29;
        e.planets[PlanetType::Ore].current_production = 2455;
        e.treaties[3] = Treaty {
            days_left: 14,
            kind: TreatyKind::Custom,
            pending: PendingAction::Accepted,
            cruisers_percent: 10,
            soldiers_percent: 50,
        };
        e
    }

    #[test]
    fn a_galaxy_round_trips() {
        let mut rng = Rng::new(u64::MAX, 3);
        rng.next_u32();
        let mut db = GalaxyDb::in_memory(&galaxy(), rng.state()).unwrap();
        let a = busy_empire(0);
        let b = busy_empire(7);
        let mut g = galaxy();
        g.solar_master = Some(7);
        g.weapons_master = Some(0);
        g.lottery_tickets = 12;
        g.lottery_winner = Some(7);
        g.lottery_prize = 3_132_000;
        g.nuclear_power = 404;
        g.nuclear_divisor = 3;
        g.psionic_price = 5_000_000;
        db.save(&g, &[&a, &b], rng.state()).unwrap();
        let state = db.load().unwrap();
        assert_eq!(state.galaxy, g);
        assert_eq!(state.rng, rng.state());
        assert_eq!(state.empires, [a, b]);
        assert_eq!(state.free_slot(), Some(1));
        assert_eq!(state.empire_of("user7").unwrap().number, 7);
        assert!(state.bonds.is_empty() && state.notices.is_empty());
    }

    #[test]
    fn bonds_and_notices_round_trip() {
        let mut db = GalaxyDb::in_memory(&galaxy(), RngState::default()).unwrap();
        let bond = |issuer| Bond {
            holder: 2,
            issuer,
            name: "Empire 7 Bonds".into(),
            count: 4,
            payout: 40_000,
            due_time: 4_000_000_000,
            due_turn: -3,
        };
        let bonds = vec![
            bond(Issuer::Treasury),
            bond(Issuer::Empire(7)),
            bond(Issuer::Gone),
            bond(Issuer::Settled),
        ];
        let notice = |kind| Notice {
            recipient: 7,
            time: 1_000,
            kind,
        };
        let notices = vec![
            notice(NoticeKind::BondPayoff {
                credits: 40_000,
                assets_sold: true,
            }),
            notice(NoticeKind::Invaded {
                by: 2,
                score: -3,
                planets: 4,
                credits: 5,
                soldiers: 6,
                defense_stations: 7,
                heavy_cruisers: 8,
                light_cruisers: 9,
            }),
            notice(NoticeKind::AllyDefended {
                ally: 3,
                attacker: 2,
                soldiers: 33,
                heavy_cruisers: 1,
            }),
            notice(NoticeKind::Ambushed {
                by: None,
                soldiers: 12,
            }),
            notice(NoticeKind::Ambushed {
                by: Some(2),
                soldiers: 0,
            }),
            notice(NoticeKind::Nuked { by: 2, planets: 59 }),
            notice(NoticeKind::Gassed {
                by: 2,
                killed: 509,
                sabotaged: true,
            }),
            notice(NoticeKind::Psionic { by: 2 }),
            notice(NoticeKind::CovertCaught {
                by: 2,
                operation: Operation::SetUp,
                framed: Some(4),
            }),
            notice(NoticeKind::CovertCaught {
                by: 2,
                operation: Operation::Spy,
                framed: None,
            }),
            notice(NoticeKind::FoodBombed { megatons: 300 }),
            notice(NoticeKind::InterceptCaught { by: 2 }),
            notice(NoticeKind::BribeCaught { by: 4 }),
            notice(NoticeKind::MissionResult {
                target: 3,
                operation: Operation::Hostages,
                framed: None,
                success: true,
                amount: 120_000,
            }),
        ];
        let deals = vec![Deal {
            sender: 2,
            receiver: 7,
            status: Status::Accepted,
            offer: Goods {
                soldiers: 400,
                food: 2_000,
                ..Goods::default()
            },
            demand: Goods {
                credits: 20_000,
                agents: 3,
                ..Goods::default()
            },
            days_left: 2,
        }];
        let missions = vec![Mission {
            operation: Operation::SetUp,
            sender: 2,
            target: 7,
            framed: Some(3),
            success: true,
        }];
        let mut pirates = sre_core::pirate::create_teams(5, &mut Rng::new(1, 1));
        pirates[3].credits = 12_345;
        pirates[3].planets[PlanetType::Ore as usize] = 40;
        pirates[3].grudges[7] = 2;
        let messages = vec![
            Message {
                sender: 2,
                from: "Gregorious".into(),
                anonymous: true,
                public: false,
                written: 50,
                expires: None,
                lines: vec!["Hello,".into(), "".into(), "bye".into()],
                recipients: vec![
                    Recipient {
                        slot: 7,
                        intercepted: false,
                    },
                    Recipient {
                        slot: 4,
                        intercepted: true,
                    },
                ],
                dismissed: Vec::new(),
            },
            Message {
                sender: 7,
                from: "Second".into(),
                anonymous: false,
                public: true,
                written: 60,
                expires: Some(60 + 86_400),
                lines: vec!["To all".into()],
                recipients: Vec::new(),
                dismissed: vec![3],
            },
        ];
        let news: Vec<News> = [
            NewsKind::Masthead(Paper::Rahad),
            NewsKind::ScienceStation {
                number: 4521,
                letter: 'K',
            },
            NewsKind::SolarMaster {
                empire: "Gregorious".into(),
                again: true,
                bonus: 2_000,
            },
            NewsKind::Interest {
                change: RateChange::Weakening,
                rate: 5,
            },
            NewsKind::Invasion {
                attacker: "Second".into(),
                victim: "Gregorious".into(),
                verb: InvasionVerb::Demolished,
            },
            NewsKind::Raid {
                empire: "Second".into(),
                pirate: PirateName {
                    first_word: 11,
                    second_word: 13,
                    color: 10,
                },
                won: true,
            },
            NewsKind::CaughtSetUp {
                by: "A".into(),
                framed: "B".into(),
                target: "C".into(),
            },
            NewsKind::GameReset,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, kind)| News {
            day: 3,
            time: 100 + i as i64,
            kind,
        })
        .collect();
        let (mut a, b) = (busy_empire(2), busy_empire(7));
        a.last_news = 77;
        a.intercepts[4] = 3;
        a.bribed = 1 << 7 | 1 << 24;
        a.covert_done[3] = 1 << 5;
        a.covert_done[7] = u32::MAX >> 7;
        db.save_with(
            &galaxy(),
            &[&a, &b],
            Some(Shared {
                bonds: &bonds,
                notices: &notices,
                deals: &deals,
                missions: &missions,
                pirates: &pirates,
                messages: &messages,
                news: &news,
            }),
            RngState::default(),
        )
        .unwrap();
        // A plain save leaves them.
        db.save(&galaxy(), &[&a], RngState::default()).unwrap();
        let state = db.load().unwrap();
        assert_eq!(state.bonds, bonds);
        assert_eq!(state.notices, notices);
        assert_eq!(state.deals, deals);
        assert_eq!(state.missions, missions);
        assert_eq!(state.pirates, pirates);
        assert_eq!(state.messages, messages);
        assert_eq!(state.news, news);
        assert_eq!(state.empires[0].last_news, 77);
        assert_eq!(state.empires[0].intercepts[4], 3);
        assert_eq!(state.empires[0].bribed, 1 << 7 | 1 << 24);
        assert_eq!(state.empires[0].covert_done, a.covert_done);
        // Saving a shorter list replaces them; an erased empire loses its
        // notices.
        db.save_with(
            &galaxy(),
            &[],
            Some(Shared {
                bonds: &bonds[..1],
                notices: &notices,
                deals: &[],
                missions: &[],
                pirates: &pirates[..2],
                messages: &messages[1..],
                news: &[],
            }),
            RngState::default(),
        )
        .unwrap();
        db.delete_empire(7).unwrap();
        let state = db.load().unwrap();
        assert_eq!(state.bonds, bonds[..1]);
        assert!(state.notices.is_empty());
        assert_eq!(state.pirates, pirates[..2]);
        assert_eq!(state.messages, messages[1..]);
        assert!(state.news.is_empty());
    }

    #[test]
    fn a_version_1_galaxy_is_upgraded() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("old.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(MIGRATIONS[0]).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
            // A galaxy row with the version-1 columns only.
            let g = galaxy();
            conn.execute(
                "INSERT INTO galaxy VALUES (1, ?1, 1, 1, 5, 20, 15, -1, 3, ?2, ?2, ?2, ?2,
                     70000, 100, 10000, 3)",
                params![g.name, g.started],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO rng (id, state, increment) VALUES (1, 5, 7)",
                [],
            )
            .unwrap();
        }
        let db = GalaxyDb::open(&path).unwrap();
        let version: i64 = db
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let state = db.load().unwrap();
        assert_eq!(state.galaxy, galaxy());
        assert!(state.bonds.is_empty());
    }

    #[test]
    fn saving_again_updates_in_place() {
        let mut db = GalaxyDb::in_memory(&galaxy(), RngState::default()).unwrap();
        let mut empire = busy_empire(2);
        db.save(&galaxy(), &[&empire], RngState::default()).unwrap();
        empire.money = 5;
        empire.planets[PlanetType::Ore].count = 30;
        empire.treaties[3] = Treaty::default();
        let mut g = galaxy();
        g.food_market = 1;
        db.save(&g, &[&empire], RngState::default()).unwrap();
        let state = db.load().unwrap();
        assert_eq!(state.galaxy.food_market, 1);
        assert_eq!(state.empires, [empire]);
    }

    #[test]
    fn names_are_unique_ignoring_case() {
        let mut db = GalaxyDb::in_memory(&galaxy(), RngState::default()).unwrap();
        let a = busy_empire(0);
        let mut b = busy_empire(1);
        b.name = a.name.to_uppercase();
        db.save(&galaxy(), &[&a], RngState::default()).unwrap();
        assert!(matches!(
            db.save(&galaxy(), &[&b], RngState::default()),
            Err(StoreError::Duplicate)
        ));
        // The failed save changed nothing.
        assert_eq!(db.load().unwrap().empires, [a]);
    }

    #[test]
    fn one_empire_per_user() {
        let mut db = GalaxyDb::in_memory(&galaxy(), RngState::default()).unwrap();
        let a = busy_empire(0);
        let mut b = busy_empire(1);
        b.owner = a.owner.clone();
        db.save(&galaxy(), &[&a], RngState::default()).unwrap();
        assert!(matches!(
            db.save(&galaxy(), &[&b], RngState::default()),
            Err(StoreError::Duplicate)
        ));
    }

    #[test]
    fn deleting_an_empire_frees_its_slot() {
        let mut db = GalaxyDb::in_memory(&galaxy(), RngState::default()).unwrap();
        let (a, b) = (busy_empire(0), busy_empire(1));
        db.save(&galaxy(), &[&a, &b], RngState::default()).unwrap();
        db.delete_empire(0).unwrap();
        let state = db.load().unwrap();
        assert_eq!(state.empires, [b]);
        assert_eq!(state.free_slot(), Some(0));
    }

    #[test]
    fn create_and_open_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("galaxies").join("lmc.db");
        let rng = Rng::new(42, 1).state();
        GalaxyDb::create(&path, &galaxy(), rng).unwrap();
        assert!(matches!(
            GalaxyDb::create(&path, &galaxy(), rng),
            Err(StoreError::AlreadyExists)
        ));
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o664);
        let state = GalaxyDb::open(&path).unwrap().load().unwrap();
        assert_eq!(state.galaxy.name, "Large Magellanic Cloud");
        assert_eq!(state.rng, rng);
        assert!(state.empires.is_empty());
    }

    #[test]
    fn a_backup_is_a_full_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("g.db");
        let mut db = GalaxyDb::create(&path, &galaxy(), RngState::default()).unwrap();
        db.save(&galaxy(), &[&busy_empire(4)], RngState::default())
            .unwrap();
        let copy = tmp.path().join("backup").join("g.db");
        db.backup_to(&copy).unwrap();
        db.backup_to(&copy).unwrap();
        let state = GalaxyDb::open(&copy).unwrap().load().unwrap();
        assert_eq!(state.empires, [busy_empire(4)]);
    }

    #[test]
    fn a_newer_schema_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("g.db");
        GalaxyDb::create(&path, &galaxy(), RngState::default()).unwrap();
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        assert!(matches!(
            GalaxyDb::open(&path),
            Err(StoreError::SchemaTooNew { found: 11, .. })
        ));
    }

    #[test]
    fn out_of_range_values_are_reported() {
        let mut db = GalaxyDb::in_memory(&galaxy(), RngState::default()).unwrap();
        db.save(&galaxy(), &[&busy_empire(0)], RngState::default())
            .unwrap();
        db.conn
            .execute("UPDATE empire SET violence = 70000", [])
            .unwrap();
        assert!(matches!(
            db.load(),
            Err(StoreError::BadValue {
                column: "violence",
                value: 70000,
                ..
            })
        ));
    }
}
