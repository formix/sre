use std::fmt;
use std::io;

#[derive(Debug)]
pub enum StoreError {
    Sqlite(rusqlite::Error),
    Io(io::Error),
    /// The database was written by a newer version of the program.
    SchemaTooNew {
        found: i64,
        supported: i64,
    },
    /// A galaxy database already exists at this path.
    AlreadyExists,
    /// The database holds no galaxy (not created by `sre reset`).
    NoGalaxy,
    /// A stored value does not fit its field.
    BadValue {
        table: &'static str,
        column: &'static str,
        value: i64,
    },
    /// Another empire of this galaxy has that name (ignoring case) or owner.
    Duplicate,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Sqlite(e) => write!(f, "database error: {e}"),
            StoreError::Io(e) => write!(f, "{e}"),
            StoreError::SchemaTooNew { found, supported } => write!(
                f,
                "the galaxy database has version {found}; this program reads up to {supported}"
            ),
            StoreError::AlreadyExists => f.write_str("the galaxy database already exists"),
            StoreError::NoGalaxy => f.write_str("the database holds no galaxy"),
            StoreError::BadValue {
                table,
                column,
                value,
            } => write!(f, "bad value {value} in {table}.{column}"),
            StoreError::Duplicate => f.write_str("an empire with that name or owner exists"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Sqlite(e) => Some(e),
            StoreError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        if let rusqlite::Error::SqliteFailure(code, _) = &error
            && code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
        {
            return StoreError::Duplicate;
        }
        StoreError::Sqlite(error)
    }
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        StoreError::Io(error)
    }
}

pub type Result<T> = std::result::Result<T, StoreError>;
