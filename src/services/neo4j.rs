use crate::common::errors::error_mapper;
use crate::common::settings::Neo4jSettings;
use loco_rs::Result;
use tokio::sync::OnceCell;

static NEO4J_CLIENT: OnceCell<neo4rs::Graph> = OnceCell::const_new();

#[derive(Clone, Debug)]
pub struct Neo4jClient {
    pub username: String,
    pub password: String,
    pub uri: String,
}

impl Neo4jClient {
    pub fn from_settings(settings: &Neo4jSettings) -> Self {
        Self {
            username: settings.username.clone(),
            password: settings.password.clone(),
            uri: settings.url.clone(),
        }
    }

    pub async fn connect(&self) -> Result<neo4rs::Graph> {
        neo4rs::Graph::new(&self.uri, &self.username, &self.password)
            .await
            .map_err(error_mapper(
                "Unable to connect to Neo4j database".to_string(),
            ))
    }

    pub async fn shared(client: &Neo4jClient) -> Result<&'static neo4rs::Graph> {
        NEO4J_CLIENT.get_or_try_init(|| async {
            client.connect().await
        }).await
    }

    // Alternative: Initialize once and get shared reference later
    pub async fn initialize(client: &Neo4jClient) -> Result<()> {
        NEO4J_CLIENT.get_or_try_init(|| async {
            client.connect().await
        }).await?;
        Ok(())
    }

    pub fn get_shared() -> Option<&'static neo4rs::Graph> {
        NEO4J_CLIENT.get()
    }
}
