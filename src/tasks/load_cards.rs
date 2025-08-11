use crate::common;
use crate::common::errors::error_mapper;
use crate::services::HttpClient;
use loco_rs::prelude::*;
use loco_rs::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use uuid::Uuid;

#[derive(Deserialize)]
struct BulkData {
    object: String,
    id: String,
    #[serde(alias = "type")]
    object_type: String,
    updated_at: String,
    uri: String,
    name: String,
    description: String,
    size: u64,
    download_uri: String,
    content_type: String,
    content_encoding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedCard {
    pub id: Uuid,
    pub object: String,
    pub component: String,
    pub name: String,
    pub type_line: String,
    pub uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardFace {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cmc: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_indicator: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defense: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub illustration_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_uris: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty: Option<String>,
    pub mana_cost: String,
    pub name: String,
    pub object: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardGameplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_parts: Option<Vec<RelatedCard>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_faces: Option<Vec<CardFace>>,
    pub cmc: f64,
    pub color_identity: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_indicator: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defense: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edhrec_rank: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_changer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_modifier: Option<String>,
    pub keywords: Vec<String>,
    pub legalities: HashMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life_modifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_cost: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oracle_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penny_rank: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub produced_mana: Option<Vec<String>>,
    pub reserved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    pub type_line: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    // CardGameplay fields (flattened)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_parts: Option<Vec<RelatedCard>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_faces: Option<Vec<CardFace>>,
    pub cmc: f64,
    pub color_identity: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_indicator: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defense: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edhrec_rank: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_changer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_modifier: Option<String>,
    pub keywords: Vec<String>,
    pub legalities: HashMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life_modifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_cost: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oracle_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penny_rank: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub produced_mana: Option<Vec<String>>,
    pub reserved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    pub type_line: String,

    // Card-specific fields
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arena_id: Option<i32>,
    pub id: Uuid,
    pub lang: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtgo_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtgo_foil_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiverse_ids: Option<Vec<i32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcgplayer_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcgplayer_etched_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardmarket_id: Option<i32>,
    pub object: String,
    pub layout: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oracle_id: Option<Uuid>,
    pub prints_search_uri: String,
    pub rulings_uri: String,
    pub scryfall_uri: String,
    pub uri: String,
    pub collector_number: String,
    pub set: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardWithTags {
    // All Card fields (flattened)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_parts: Option<Vec<RelatedCard>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_faces: Option<Vec<CardFace>>,
    pub cmc: f64,
    pub color_identity: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_indicator: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defense: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edhrec_rank: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_changer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_modifier: Option<String>,
    pub keywords: Vec<String>,
    pub legalities: HashMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life_modifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_cost: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oracle_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penny_rank: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub produced_mana: Option<Vec<String>>,
    pub reserved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    pub type_line: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arena_id: Option<i32>,
    pub id: Uuid,
    pub lang: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtgo_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtgo_foil_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiverse_ids: Option<Vec<i32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcgplayer_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcgplayer_etched_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardmarket_id: Option<i32>,
    pub object: String,
    pub layout: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oracle_id: Option<Uuid>,
    pub prints_search_uri: String,
    pub rulings_uri: String,
    pub scryfall_uri: String,
    pub uri: String,
    pub collector_number: String,
    pub set: String,

    // CardWithTags-specific field
    pub otags: Vec<String>,
}

pub struct LoadCards;
#[async_trait]
impl Task for LoadCards {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "load_cards".to_string(),
            detail: "Gets oracle card data from Scryfall.".to_string(),
        }
    }
    async fn run(&self, app_context: &AppContext, _vars: &task::Vars) -> Result<()> {
        let client = HttpClient::shared_scryfall();

        let settings = match &app_context.config.settings {
            None => {
                return Err(loco_rs::Error::string("Settings not loaded."));
            }
            Some(settings) => settings,
        };

        let loaded_settings = common::settings::Settings::from_json(settings)?;

        // We just need the oracle cards for making a knowledge graph

        let bulk_card_url = reqwest::Url::parse(&loaded_settings.scryfall.api_url)
            .map_err(error_mapper(
                "Failed to parse Scryfall API base url".to_string(),
            ))?
            .join("/bulk-data/oracle-cards")
            .map_err(error_mapper(
                "Failed to parse Scryfall API bulk data url".to_string(),
            ))?;

        let bulk_data_response = client
            .get(bulk_card_url)
            .send()
            .await
            .map_err(error_mapper("Error obtaining bulk data".to_string()))?;

        let bulk_card_data = bulk_data_response
            .json::<BulkData>()
            .await
            .map_err(error_mapper(
                "Error obtaining JSON for bulk data".to_string(),
            ))?;

        match app_context.cache.get::<String>("oracle_updated").await? {
            Some(oracle_updated) => {
                let cached_oracle_updated =
                    chrono::DateTime::parse_from_str(&oracle_updated, "%Y-%m-%dT%H:%M:%S%.f%z")
                        .unwrap();

                let oracle_updated = chrono::DateTime::parse_from_str(
                    &bulk_card_data.updated_at,
                    "%Y-%m-%dT%H:%M:%S%.f%z",
                )
                .unwrap();

                // If the bulk data hasn't been updated since we last cached it, we don't need to
                // do anything.
                if oracle_updated <= cached_oracle_updated {
                    return Ok(());
                }
            }
            None => {}
        }

        // From here:
        // Need to grab the actual card data and tags, save those bits of data
        // Send things off to the knowledge graph worker

        // Might need to migrate these to dedicated functions

        let oracle_card_response = client
            .get(&bulk_card_data.download_uri)
            .send()
            .await
            .map_err(error_mapper("Error obtaining oracle data".to_string()))?;

        let mut oracle_data_file = File::create("data/oracle_cards/data.json")?;
        oracle_data_file.write_all(
            oracle_card_response
                .text()
                .await
                .map_err(error_mapper("Unable to get text response".to_string()))?
                .as_bytes(),
        )?;

        // Update the cache last since we don't want to risk missing an update
        // TODO: Uncomment this once the feature is complete
        // app_context
        //     .cache
        //     .insert("oracle_updated", &bulk_card_data.updated_at)
        //     .await?;

        Ok(())
    }
}
