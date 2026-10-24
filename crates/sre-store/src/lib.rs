//! Storage of the SRE remake (`docs/DESIGN.md`, "Galaxies", "Concurrency",
//! "Storage"): one SQLite database per galaxy, the data directory, and the
//! lock that lets one player at a time into a galaxy.

pub mod db;
pub mod error;
pub mod lock;
pub mod paths;

pub use db::{GalaxyDb, GalaxyState, Shared};
pub use error::StoreError;
pub use lock::{GalaxyLock, Holder};
pub use paths::DataDir;
