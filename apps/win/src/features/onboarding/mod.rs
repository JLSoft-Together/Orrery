mod tour;
mod whats_new;

pub use tour::{OnboardingView, TourStep};
pub use whats_new::WhatsNewView;

pub const TOUR_ID: &str = "onboarding";
pub const WHATS_NEW_ID: &str = "whats-new";
