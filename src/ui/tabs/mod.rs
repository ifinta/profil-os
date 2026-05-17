pub mod profile;
pub mod filter;
pub mod display;

use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Tab {
    #[default]
    Profile,
    Filter,
    Display,
}

impl Tab {
    pub fn name(self) -> &'static str {
        match self {
            Tab::Profile => "profile",
            Tab::Filter => "filter",
            Tab::Display => "display",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "profile" => Some(Tab::Profile),
            "filter" => Some(Tab::Filter),
            "display" => Some(Tab::Display),
            _ => None,
        }
    }
}
