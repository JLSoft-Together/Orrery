use crate::git::fwd::dto;
use std::collections::BTreeMap;

dto! {
    pub struct ExtPrereqs {
        pub node: bool,
        pub uv: bool,
        pub docker: bool,
    }
}

dto! {
    pub struct ExtPluginRow {
        pub id: String,
        pub scope: String,
        pub enabled: bool,
    }
}

dto! {
    pub struct ExtConfigured {
        pub name: String,
        pub scopes: Vec<String>,
    }
}

dto! {
    pub struct ExtSkills {
        pub user: Vec<String>,
        pub project: Vec<String>,
    }
}

dto! {
    pub struct ExtSkillDirs {
        pub user: String,
        pub project: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ExtStatus {
        pub cli: bool,
        pub dir: Option<String>,
        pub prereqs: ExtPrereqs,
        pub plugins: Vec<ExtPluginRow>,
        pub marketplaces: Vec<String>,
        pub configured: Vec<ExtConfigured>,
        pub skills: ExtSkills,
        pub skill_dirs: ExtSkillDirs,
    }
}

dto! {
    pub struct ExtMcpRow {
        pub name: String,
        pub state: String,
        pub scopes: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub plugin: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub connector: Option<bool>,
    }
}

dto! {
    pub struct ExtMcpList {
        #[cfg_attr(test, ts(type = "number"))]
        pub at: f64,
        pub servers: Vec<ExtMcpRow>,
    }
}

dto! {
    pub struct ExtResult {
        pub ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub detail: Option<String>,
    }
}

dto! {
    pub struct ExtAvailablePlugin {
        pub id: String,
        pub name: String,
        pub marketplace: String,
        pub description: String,
    }
}

dto! {
    pub struct ExtSourceDone {
        pub ok: bool,
        pub marketplace: String,
        pub plugins: Vec<ExtAvailablePlugin>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum ExtSourceOutcome {
        Done(ExtSourceDone),
        Result(ExtResult),
    }
}

dto! {
    pub struct ExtProjectMcpRow {
        pub name: String,
        pub scope: String,
        pub enabled: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub locked: Option<bool>,
    }
}

dto! {
    pub struct ExtProjectPluginRow {
        pub name: String,
        pub enabled: bool,
        pub scope: String,
    }
}

dto! {
    pub struct ExtProjectDone {
        pub ok: bool,
        pub dir: String,
        pub mcp: Vec<ExtProjectMcpRow>,
        pub plugins: Vec<ExtProjectPluginRow>,
    }
}

dto! {
    pub struct ExtCodeFailure {
        pub ok: bool,
        pub code: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum ExtProjectOutcome {
        Failed(ExtCodeFailure),
        Done(ExtProjectDone),
    }
}

dto! {
    pub struct ExtUsageDone {
        pub ok: bool,
        #[cfg_attr(test, ts(type = "number"))]
        pub total: f64,
        #[cfg_attr(test, ts(type = "Record<string, number>"))]
        pub servers: BTreeMap<String, f64>,
        #[cfg_attr(test, ts(type = "Record<string, number>"))]
        pub namespaces: BTreeMap<String, f64>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum ExtUsageOutcome {
        Failed(ExtCodeFailure),
        Done(ExtUsageDone),
    }
}

#[derive(Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct ExtFieldValues(pub BTreeMap<String, String>);

impl std::fmt::Debug for ExtFieldValues {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ExtFieldValues(..)")
    }
}

dto! {
    pub struct ExtInstallRequest {
        pub id: String,
        #[cfg_attr(test, ts(type = "Record<string, string>"))]
        pub values: ExtFieldValues,
        pub scope: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub dir: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub plugins: Option<Vec<String>>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum ExtNames {
        One(String),
        Many(Vec<String>),
    }
}

dto! {
    pub struct ExtRemoveRequest {
        pub kind: String,
        pub name: ExtNames,
        pub scope: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub dir: Option<String>,
    }
}

dto! {
    #[serde(tag = "type", rename_all = "lowercase")]
    pub enum ExtSourceRequest {
        Marketplace {
            repo: String,
        },
        Mcp {
            name: String,
            url: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[cfg_attr(test, ts(optional))]
            header: Option<String>,
            scope: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[cfg_attr(test, ts(optional))]
            dir: Option<String>,
        },
        Plugin {
            ids: Vec<String>,
            scope: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[cfg_attr(test, ts(optional))]
            dir: Option<String>,
        },
    }
}

dto! {
    pub struct ExtProjectChange {
        pub kind: String,
        pub name: String,
        pub enabled: bool,
    }
}

dto! {
    pub struct ExtProjectToggleRequest {
        pub dir: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub kind: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub changes: Option<Vec<ExtProjectChange>>,
    }
}
