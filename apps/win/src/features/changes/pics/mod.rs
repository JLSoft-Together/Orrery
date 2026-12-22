pub mod model;
mod view;

use std::time::Duration;

pub use view::{ImageDiff, ImageSlot, ImageState};

pub const DEADLINE: Duration = Duration::from_secs(10);
