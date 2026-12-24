//! Lazboring core: all app logic, independent of the UI and of Android.

pub mod auth;
pub mod catalog;
pub mod clock;
pub mod engine;
pub mod events;
pub mod format;
pub mod model;
pub mod onerm;
pub mod plates;
pub mod progression;
pub mod sensors;
pub mod storage;
pub mod workout;

pub use clock::{Date, Now};
pub use engine::{DayOutcome, Engine, Period};
pub use model::State;
pub mod step_counter;
pub mod fusion;
pub mod journal;
pub mod route;
pub mod vehicle;
pub mod walk;
