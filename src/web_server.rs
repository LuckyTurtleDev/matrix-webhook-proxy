use anyhow::Context;
use axum::{
	Router,
	extract::{Path, Query},
	routing::get
};
use matrix_sdk::ruma::OwnedRoomId;
use serde::Deserialize;

use crate::matrix;

/// return never, unless an error occure
pub async fn run_server() -> anyhow::Result<()> {
	let app = Router::new()
		.route("/", get(|| async { "Hello, World!" }))
		.route("/send/{room_id}/{msg}", get(send));

	// run our app with hyper, listening globally on port 3000
	println!("start server");
	let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
		.await
		.context("failed to bind adress")?;
	axum::serve(listener, app)
		.await
		.context("failed to run server")?;
	Ok(())
}

#[derive(Debug, Deserialize)]
struct SendParams {
	msgtype: Option<String>
}

// TODO error handling
async fn send(
	Path((room_id, msg)): Path<(OwnedRoomId, String)>,
	Query(params): Query<SendParams>
) -> String {
	println!("send message to {msg:?} to {room_id:?}");
	let res = matrix::send_message(&room_id, &msg).await;
	match res {
		Ok(_) => "OK".to_owned(),
		Err(err) => format!("{err:?}")
	}
}
