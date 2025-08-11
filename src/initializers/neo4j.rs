use crate::common::settings::Settings;
use crate::services::neo4j::Neo4jClient;
use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Initializer},
    Result,
};

pub struct Neo4jClientInitializer;

#[async_trait]
impl Initializer for Neo4jClientInitializer {
    fn name(&self) -> String {
        "neo4j-client".to_string()
    }

    async fn before_run(&self, ctx: &AppContext) -> Result<()> {
        match &ctx.config.settings {
            Some(settings_json) => {
                let settings = Settings::from_json(settings_json)?;
                let neo4j_client = Neo4jClient::from_settings(&settings.neo4j);

                // Initialize the shared client
                Neo4jClient::initialize(&neo4j_client).await?;

                println!("Neo4j client initialized successfully.");
                Ok(())
            }
            None => return Err(loco_rs::Error::string("Settings not loaded.")),
        }
    }
}
