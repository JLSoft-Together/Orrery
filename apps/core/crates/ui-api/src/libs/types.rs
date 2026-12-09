use crate::git::fwd::dto;

dto! {
    pub struct LibsQuery {
        pub eco: String,
        pub name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub version: Option<String>,
    }
}

dto! {
    pub struct LibsRequest {
        pub queries: Vec<LibsQuery>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub fresh: Option<bool>,
    }
}

dto! {
    pub struct LibsFailure {
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum LibsOutcome<T> {
        Failed(LibsFailure),
        Done(T),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LibsLookupFound {
        pub eco: String,
        pub name: String,
        pub ok: bool,
        pub registry: String,
        pub stable: Option<String>,
        pub pre: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub checked_at: f64,
    }
}

dto! {
    pub struct LibsLookupFailed {
        pub eco: String,
        pub name: String,
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum LibsLookup {
        Found(LibsLookupFound),
        Failed(LibsLookupFailed),
    }
}

dto! {
    pub struct LibsChecked {
        pub ok: bool,
        pub results: Vec<Option<LibsLookup>>,
    }
}

dto! {
    pub struct LibsVuln {
        pub id: String,
        pub aliases: Vec<String>,
        pub summary: String,
        pub severity: String,
        pub fixed: Option<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct LibsVulnFound {
        pub eco: String,
        pub name: String,
        pub version: String,
        pub ok: bool,
        pub vulns: Vec<LibsVuln>,
        #[cfg_attr(test, ts(type = "number"))]
        pub checked_at: f64,
    }
}

dto! {
    pub struct LibsVulnFailed {
        pub eco: String,
        pub name: String,
        pub version: String,
        pub ok: bool,
        pub error: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum LibsVulnLookup {
        Found(LibsVulnFound),
        Failed(LibsVulnFailed),
    }
}

dto! {
    pub struct LibsVulnsChecked {
        pub ok: bool,
        pub results: Vec<Option<LibsVulnLookup>>,
    }
}
