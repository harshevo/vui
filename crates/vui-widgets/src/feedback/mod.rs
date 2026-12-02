//! Telling people what is going on: progress bars and spinners, alerts, skeletons while loading,
//! and empty states.

mod alert;
mod empty_state;
mod progress;
mod skeleton;

pub use alert::{AlertKind, alert, alert_with};
pub use empty_state::empty_state;
pub use progress::{Progress, ProgressWidget, Ring, RingWidget, Spinner, SpinnerWidget, progress, progress_indeterminate, ring, spinner};
pub use skeleton::{skeleton, skeleton_text};
