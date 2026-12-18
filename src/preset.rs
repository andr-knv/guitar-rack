//! Preset format (stage 5). Serialised with serde to JSON; I/O happens on the GUI thread only.

use serde::{Deserialize, Serialize};

pub const PRESET_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub version: u32,
    pub name: String,
    pub rack: Vec<ComponentState>,
    pub master_db: f32,
}

/// One slot of the Rack: component id + its parameter values (by param id).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentState {
    pub id: String,
    pub bypass: bool,
    pub params: std::collections::BTreeMap<String, f32>,
    /// Cabinet only: path to the IR file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ir_path: Option<String>,
}
