use rust_alunos::{
    build_app,
    db::create_db_pool,
    infra::utils::env::{get_value_and_stop_if_not_exists, load_env},
};

static IP_PORT_KEY: &str = "APP_ADDR";

#[tokio::main(flavor = "current_thread")]
async fn main() {
    load_env();

    let db_connection = create_db_pool();
    let addr = get_value_and_stop_if_not_exists(IP_PORT_KEY.to_string());

    let app = build_app(db_connection);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
