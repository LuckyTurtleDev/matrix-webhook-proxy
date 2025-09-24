use dotenvy::dotenv;
use tokio::try_join;

mod matrix;
mod web_server;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	dotenv().ok();
	try_join!(web_server::run_server(), matrix::run_client())?;
	Ok(())
}
