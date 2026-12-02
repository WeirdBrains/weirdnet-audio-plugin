//! The built-in plugins. Each one's default values leave in-range audio unchanged.

mod duration;
mod frequencies;
mod gain;
mod levels;
mod pitch;

pub use duration::Duration;
pub use frequencies::Frequencies;
pub use gain::Gain;
pub use levels::Levels;
pub use pitch::Pitch;
