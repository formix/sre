use std::fmt;
use std::io;

use sre_store::StoreError;
use sre_ui::Quit;

/// Why a session ended early.
#[derive(Debug)]
pub enum AppError {
    /// Ctrl+C or the end of input: not an error, the game was saved after
    /// the last completed step.
    Quit,
    /// The player chose not to wait for the galaxy, or a reset was refused:
    /// the reason was already shown.
    Stopped,
    Store(StoreError),
    Io(io::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Quit => f.write_str("quit"),
            AppError::Stopped => f.write_str("stopped"),
            AppError::Store(e) => write!(f, "{e}"),
            AppError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<Quit> for AppError {
    fn from(_: Quit) -> Self {
        AppError::Quit
    }
}

impl From<StoreError> for AppError {
    fn from(error: StoreError) -> Self {
        AppError::Store(error)
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        AppError::Io(error)
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
