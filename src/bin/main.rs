use dotenvy::dotenv;
use loco_rs::cli;
use migration::Migrator;
use warweaver::app::App;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    match dotenv() {
        Ok(_) => {
            tracing::info!("Loaded environment from .env file.");
        }
        Err(_) => {
            tracing::warn!("Unable to load environment from .env file, using existing environment.")
        }
    };
    cli::main::<App, Migrator>().await
}
