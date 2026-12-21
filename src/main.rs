use axum::Router;

use crate::{
    db::create_db_pool,
    infra::utils::env::{get_value_and_stop_if_not_exists, load_env},
};

mod db;
mod infra;

static IP_PORT_KEY: &'static str = "APP_ADDR";

#[tokio::main(flavor = "current_thread")]
async fn main() {
    load_env();

    let db_conection = create_db_pool();
    let addr = get_value_and_stop_if_not_exists(IP_PORT_KEY.to_string());

    let app = Router::new().with_state(db_conection);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
