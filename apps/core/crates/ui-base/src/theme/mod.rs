pub mod color;
pub mod contrast;
pub mod custom;
pub mod elevation;
pub mod extra;
#[rustfmt::skip]
pub mod generated;
pub mod label;
pub mod mau;
pub mod pane;
pub mod random;
pub mod resolve;
pub mod rgba;
pub mod shape;
pub mod start;

use std::collections::BTreeMap;

pub type Tokens = BTreeMap<String, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scheme {
    Light,
    Dark,
}

impl Scheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Scheme::Light => "light",
            Scheme::Dark => "dark",
        }
    }

    pub fn parse(s: &str) -> Option<Scheme> {
        match s {
            "light" => Some(Scheme::Light),
            "dark" => Some(Scheme::Dark),
            _ => None,
        }
    }

    pub fn is_light(self) -> bool {
        self == Scheme::Light
    }
}
