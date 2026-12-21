use crate::git::fwd::{bind, dto, NoArgs};
use crate::wire::StrArg;
use crate::{obj_req, pos_req};
use core_desk::{Desk, DeskEnv};
use std::collections::BTreeMap;

pub const HANDOFF_MODULE: &str = "handoff";
pub const JIN_MODULE: &str = "jin-kit";
pub const ERRSEEN_MODULE: &str = "errseen";
pub const CHANNELS: &[&str] = &["ccm:handoff-list", "ccm:handoff-preview", "ccm:real-paths", "ccm:jin-glossary", "ccm:jin-lib-index", "ccm:error-seen"];

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct HandoffItem {
        pub name: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub modified_at: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub bytes: f64,
    }
}

dto! {
    pub struct HandoffPreview {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub lines: Option<Vec<String>>,
    }
}

dto! {
    pub struct GlossaryRule {
        pub avoid: String,
        #[serde(rename = "use")]
        pub use_: String,
        pub strict: bool,
    }
}

dto! {
    pub struct JinModule {
        pub id: String,
        pub platform: String,
        pub summary: String,
        pub tags: Vec<String>,
    }
}

dto! {
    pub struct ErrorSeenHit {
        #[cfg_attr(test, ts(type = "number"))]
        pub count: i64,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub prev: Option<i64>,
    }
}

pos_req!(HandoffPreviewReq { 0 root: s, 1 name: s });
pos_req!(RealPathsReq { 0 paths: v });
obj_req!(ErrorSeenReq { project => "project": s, kind => "kind": s, text => "text": s, id => "id": s, day => "day": s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<StrArg, Vec<HandoffItem>>(desk, HANDOFF_MODULE, "ccm:handoff-list");
    bind::<HandoffPreviewReq, HandoffPreview>(desk, HANDOFF_MODULE, "ccm:handoff-preview");
    bind::<RealPathsReq, BTreeMap<String, String>>(desk, HANDOFF_MODULE, "ccm:real-paths");
    bind::<NoArgs, Option<Vec<GlossaryRule>>>(desk, JIN_MODULE, "ccm:jin-glossary");
    bind::<NoArgs, Option<Vec<JinModule>>>(desk, JIN_MODULE, "ccm:jin-lib-index");
    bind::<ErrorSeenReq, Option<ErrorSeenHit>>(desk, ERRSEEN_MODULE, "ccm:error-seen");
}
