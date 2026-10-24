//! A galaxy's SQLite database: the galaxy, its empires and the RNG state.
//!
//! The original's binary records (`docs/formats/`) give the field meanings
//! only; the tables are our own. The game saves after every turn step,
//! each save in one transaction (`docs/DESIGN.md`, "Concurrency").

use std::path::Path;

use rusqlite::{Connection, OpenFlags, Row, Transaction, params};
use sre_core::MAX_EMPIRES;
use sre_core::empire::{Empire, SupplyAllocation, TurnState, TurnStep};
use sre_core::galaxy::{Galaxy, GalaxySettings};
use sre_core::planets::PlanetType;
use sre_core::rng::RngState;
use sre_core::treaty::{PendingAction, Treaty, TreatyKind};

use crate::error::{Result, StoreError};

/// The schema version this program writes (`PRAGMA user_version`).
pub const SCHEMA_VERSION: i64 = 1;

/// The scripts that bring version n - 1 to version n, for n = 1, 2, ...
const MIGRATIONS: [&str; 1] = [r#"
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
"#];

/// Everything a galaxy database holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalaxyState {
    pub galaxy: Galaxy,
    /// By slot.
    pub empires: Vec<Empire>,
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
        Ok(GalaxyState {
            galaxy,
            empires,
            rng,
        })
    }

    /// Saves the galaxy, the given empires and the RNG state in one
    /// transaction. Empires not given are left as they are.
    pub fn save(&mut self, galaxy: &Galaxy, empires: &[&Empire], rng: RngState) -> Result<()> {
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
        tx.commit()?;
        Ok(())
    }

    /// Erases an empire (its planets and treaties go with it).
    pub fn delete_empire(&mut self, slot: usize) -> Result<()> {
        self.conn
            .execute("DELETE FROM empire WHERE slot = ?1", [slot as i64])?;
        Ok(())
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
        })
    };
    Ok(read())
}

fn save_galaxy(tx: &Transaction, g: &Galaxy) -> Result<()> {
    let s = &g.settings;
    tx.execute(
        "INSERT INTO galaxy (id, name, inflation, days_per_interval, turns_per_interval,
             protection_turns, galactic_tax_rate, planets_per_turn, regeneration_seconds,
             started, last_daily, last_hourly, last_regeneration, food_market,
             planets_market, coordinator_treasury, interest_rate)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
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
             interest_rate = excluded.interest_rate",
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
        ],
    )?;
    Ok(())
}

/// The empire columns after `slot`, in table order.
const EMPIRE_COLUMNS: [&str; 48] = [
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
];

fn save_empire(tx: &Transaction, e: &Empire) -> Result<()> {
    let t = &e.turn_state;
    let values: [&dyn rusqlite::ToSql; 48] = [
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
        e.inactive_days_left = 9;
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
        db.save(&galaxy(), &[&a, &b], rng.state()).unwrap();
        let state = db.load().unwrap();
        assert_eq!(state.galaxy, galaxy());
        assert_eq!(state.rng, rng.state());
        assert_eq!(state.empires, [a, b]);
        assert_eq!(state.free_slot(), Some(1));
        assert_eq!(state.empire_of("user7").unwrap().number, 7);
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
            Err(StoreError::SchemaTooNew { found: 2, .. })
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
