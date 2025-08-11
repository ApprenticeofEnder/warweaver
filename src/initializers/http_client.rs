use crate::services::HttpClient;
use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Initializer},
    Result,
};

pub struct HttpClientInitializer;

#[async_trait]
impl Initializer for HttpClientInitializer {
    fn name(&self) -> String {
        "http-client".to_string()
    }

    // TODO: See if you can't just migrate the thing from services into here

    async fn before_run(&self, _ctx: &AppContext) -> Result<()> {
        // Initialize the shared HTTP client early in the application lifecycle
        // This ensures it's available when needed and any configuration errors
        // are caught early
        let _http_client = HttpClient::shared_http();
        let _scryfall_client = HttpClient::shared_scryfall();

        tracing::info!("HTTP client factory initialized.");

        Ok(())
    }
}
