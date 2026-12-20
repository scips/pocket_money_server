//! Framework-free support types shared by every layer (leaf module).

pub mod clock;
pub mod error;
pub mod money;
pub mod time;

pub use clock::{Clock, FixedClock, SystemClock};
pub use error::{AppError, Result};
pub use money::{Currency, Money};
