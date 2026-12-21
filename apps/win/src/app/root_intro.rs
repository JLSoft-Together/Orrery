use super::root::Root;
use crate::features::onboarding::{OnboardingView, TOUR_ID, WHATS_NEW_ID, WhatsNewView};
use crate::vm::onboarding::{Intro, decide};
use crate::vm::prefs_store;
use gpui::{Context, Window, prelude::*};

impl Root {
    pub fn offer_intro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.is_some() {
            return;
        }
        let Some(prefs) = prefs_store::try_get(cx) else { return };
        match decide(&prefs.onboarding, crate::boot::single::version()) {
            Intro::Tour => self.show_tour(window, cx),
            Intro::WhatsNew => self.show_whats_new(window, cx),
            Intro::Nothing => {}
        }
    }

    pub fn show_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(OnboardingView::new);
        self.open_dialog(TOUR_ID, view, window, cx);
    }

    pub fn show_whats_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(WhatsNewView::new);
        self.open_dialog(WHATS_NEW_ID, view, window, cx);
    }
}
