use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TourStep {
    pub id: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<&'static str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub absent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Tour {
    pub steps: &'static [TourStep],
    pub view: &'static str,
    pub key: &'static str,
    pub i18n: &'static str,
}

pub const TOUR_STEPS: [TourStep; 3] = [
    TourStep { id: "welcome", target: None, absent: false },
    TourStep { id: "tabs", target: Some("tabs"), absent: false },
    TourStep { id: "palette", target: Some("palette"), absent: false },
];

pub const WORKSPACE_TOUR_STEPS: [TourStep; 3] = [
    TourStep { id: "new", target: Some("ws-new"), absent: false },
    TourStep { id: "split", target: Some("ws-split"), absent: true },
    TourStep { id: "keys", target: Some("compact"), absent: false },
];

pub fn tour(id: &str) -> Option<Tour> {
    match id {
        "monitor" => Some(Tour { steps: &TOUR_STEPS, view: "monitor", key: "ccm.tourDone", i18n: "tour.steps" }),
        "workspace" => Some(Tour { steps: &WORKSPACE_TOUR_STEPS, view: "workspace", key: "ccm.tourWorkspaceDone", i18n: "wsTour" }),
        _ => None,
    }
}

pub fn tour_for(view: &str, terminals: bool) -> Option<&'static str> {
    match view {
        "monitor" => Some("monitor"),
        "workspace" if terminals => Some("workspace"),
        _ => None,
    }
}

pub fn tour_done(flag: Option<&str>) -> bool {
    flag == Some("1")
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WhatsNewGate {
    pub due: bool,
    pub whats_new_open: bool,
    pub setup_open: bool,
    pub tour_open: bool,
    pub tour_due: bool,
    pub tour_shown_this_session: bool,
}

pub fn can_offer_whats_new(g: &WhatsNewGate) -> bool {
    g.due && !g.tour_shown_this_session && !g.whats_new_open && !g.setup_open && !g.tour_open && !g.tour_due
}
