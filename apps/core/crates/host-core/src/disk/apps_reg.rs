use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

mod parse;
pub use parse::*;
mod derive;
pub use derive::*;
mod uninstall;
pub use uninstall::*;

#[derive(Clone, Debug, PartialEq)]
pub enum RegValue {
    Str(String),
    Num(f64),
    Multi(Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegKey {
    pub key: String,
    pub values: HashMap<String, RegValue>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegSource {
    pub key: &'static str,
    pub scope: &'static str,
    pub arch: Option<&'static str>,
}

pub const REG_SOURCES: [RegSource; 3] = [
    RegSource { key: "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", scope: "machine", arch: Some("64") },
    RegSource { key: "HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall", scope: "machine", arch: Some("32") },
    RegSource { key: "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall", scope: "user", arch: None },
];

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub publisher: Option<String>,
    pub version: Option<String>,
    pub installed_at: Option<f64>,
    pub size: Option<f64>,
    pub size_from: Option<&'static str>,
    pub location: Option<String>,
    pub source: &'static str,
    pub scope: &'static str,
    pub arch: Option<&'static str>,
    pub bundle_id: Option<String>,
    pub last_used: Option<f64>,
    pub uninstall: Option<String>,
    pub blocked: Option<&'static str>,
}

impl App {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "name": self.name, "publisher": self.publisher, "version": self.version, "installedAt": self.installed_at,
            "size": self.size, "sizeFrom": self.size_from, "location": self.location, "source": self.source, "scope": self.scope,
            "arch": self.arch, "bundleId": self.bundle_id, "lastUsed": self.last_used, "uninstall": self.uninstall, "blocked": self.blocked,
        })
    }
}

