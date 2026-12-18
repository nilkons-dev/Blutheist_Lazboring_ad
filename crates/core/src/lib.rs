//! Lazboring core: all app logic, independent of the UI and of Android.

pub mod auth;
pub mod clock;
pub mod engine;
pub mod format;
pub mod model;
pub mod sensors;
pub mod storage;

pub use clock::{Date, Now};
pub use engine::{DayOutcome, Engine, Period};
pub use model::State;
