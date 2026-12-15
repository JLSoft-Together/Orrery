use crate::git::fwd::dto;
use crate::release::ReleaseMark;

dto! {
    pub struct BoardCommit {
        pub hash: String,
        pub kind: String,
        pub subject: String,
    }
}

dto! {
    pub struct BoardGit {
        pub available: bool,
        pub tag: Option<String>,
        pub total: u32,
        pub feat: u32,
        pub fix: u32,
        pub other: u32,
        pub commits: Vec<BoardCommit>,
    }
}

dto! {
    pub struct BoardVersion {
        pub name: Option<String>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub code: Option<f64>,
    }
}

dto! {
    pub struct BoardPreflight {
        pub green: bool,
        pub fail: u32,
        pub warn: u32,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BoardBuild {
        pub name: String,
        pub path: String,
        pub kind: String,
        pub status: String,
        pub version_name: Option<String>,
        pub version_code: Option<String>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub file_size: Option<f64>,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
        pub skipped: bool,
    }
}

dto! {
    pub struct BoardReview {
        pub status: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub since: f64,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
    }
}

dto! {
    pub struct BoardStep {
        pub id: String,
        pub state: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BoardApp {
        pub kind: String,
        pub dir: String,
        pub name: String,
        pub version: BoardVersion,
        pub label: String,
        pub variants: Vec<String>,
        pub preflight: BoardPreflight,
        pub released: Option<ReleaseMark>,
        pub last_build: Option<BoardBuild>,
        pub review: Option<BoardReview>,
        pub steps: Vec<BoardStep>,
    }
}

dto! {
    pub struct BoardQaRun {
        pub stamp: String,
        pub fails: u32,
        pub checked: u32,
        pub total: u32,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct BoardChecklist {
        pub exists: bool,
        pub source: String,
        pub items: u32,
        pub last_run: Option<BoardQaRun>,
    }
}

dto! {
    pub struct BoardScnRun {
        pub stamp: String,
        pub passed: u32,
        pub failed: u32,
        pub stopped: bool,
    }
}

dto! {
    pub struct BoardScenarios {
        pub count: u32,
        pub broken: u32,
        pub running: bool,
        pub last: Option<BoardScnRun>,
    }
}

dto! {
    pub struct BoardCase {
        pub stamp: String,
        pub crashes: u32,
        pub marks: u32,
    }
}

dto! {
    pub struct BoardCases {
        pub count: u32,
        pub latest: Option<BoardCase>,
    }
}

dto! {
    pub struct BoardQa {
        pub checklist: Option<BoardChecklist>,
        pub scenarios: Option<BoardScenarios>,
        pub cases: Option<BoardCases>,
    }
}

dto! {
    pub struct BoardCrash {
        pub live: u32,
        pub sigs: u32,
        pub total: u32,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub last: Option<f64>,
        pub top: Option<String>,
    }
}

dto! {
    pub struct ReleaseBoard {
        pub ok: bool,
        pub root: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
        pub git: BoardGit,
        pub apps: Vec<BoardApp>,
        pub qa: BoardQa,
        pub crash: Option<BoardCrash>,
    }
}

dto! {
    pub struct BumpLine {
        pub line: u32,
        pub before: String,
        pub after: String,
    }
}

dto! {
    pub struct ReleaseBump {
        pub ok: bool,
        pub app: String,
        pub name: String,
        pub kind: String,
        pub file: String,
        pub from: BoardVersion,
        pub to: BoardVersion,
        pub lines: Vec<BumpLine>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub written: Option<bool>,
    }
}
