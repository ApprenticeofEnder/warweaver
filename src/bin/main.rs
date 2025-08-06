use loco_rs::cli;
use migration::Migrator;
use warweaver::app::App;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    cli::main::<App, Migrator>().await
}
