use loco_rs::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Neo4jSettings {
    pub username: String,
    pub password: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct ScryfallSettings {
    pub api_url: String,
    pub data_url: String,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Settings {
    pub allow_list: Option<Vec<String>>,
    pub neo4j: Neo4jSettings,
    pub scryfall: ScryfallSettings,
}

impl Settings {
    pub fn from_json(value: &serde_json::Value) -> Result<Self> {
        Ok(serde_json::from_value(value.clone())?)
    }
}
