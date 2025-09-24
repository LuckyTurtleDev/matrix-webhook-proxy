use std::sync::OnceLock;

use anyhow::Context;
use envconfig::Envconfig;
use matrix_sdk::{
	Client, OwnedServerName,
	config::SyncSettings,
	ruma::{
		RoomId, events::room::message::RoomMessageEventContent, user_id::OwnedUserId
	}
};

#[derive(Envconfig)]
struct Config {
	user_id: OwnedUserId,
	passwort: String,
	server_name: OwnedServerName
}

static CLIENT: OnceLock<Client> = OnceLock::new();

/// spawn the matrix client. return never, unless an error occure
pub async fn run_client() -> anyhow::Result<()> {
	let config = Config::init_from_env()?;
	let client = Client::builder()
		.server_name(&config.server_name)
		.build()
		.await
		.context("initialization of matrix client failed")?;
	client
		.matrix_auth()
		.login_username(&config.user_id, &config.passwort)
		.send()
		.await
		.context("matrix login failed")?;
	CLIENT.set(client.clone()).unwrap(); // this is only an ARC
	client
		.sync(SyncSettings::default())
		.await
		.context("matrix client error")?;
	Ok(())
}

pub async fn send_message(room_id: &RoomId, message: &str) -> anyhow::Result<()> {
	let client = CLIENT.get().unwrap();
	let room = client
		.get_room(room_id)
		.with_context(|| format!("room with id \"{room_id}\" do not exist"))?;
	let event = RoomMessageEventContent::text_plain(message);
	room.send(event).await.context("failed to send event")?;
	Ok(())
}
