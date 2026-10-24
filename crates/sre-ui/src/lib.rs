//! Texts, terminal and console of the SRE remake (`docs/DESIGN.md`,
//! "Text", "Terminal UI").

pub mod console;
pub mod cp437;
pub mod format;
pub mod i18n;
pub mod terminal;

pub use console::Console;
pub use terminal::{Quit, Term, Terminal};
