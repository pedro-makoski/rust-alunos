use axum::{
    Router,
    routing::{delete, get, post},
};

use crate::{
    db::DbPool,
    domain::user::controllers::user_controller,
};

pub fn user_routes() -> Router<DbPool> {
    Router::new()
        .route("/user/login", post(user_controller::login))
        .route("/user/create-account", post(user_controller::create_account))
        .route("/user/deslogin", delete(user_controller::deslogin))
        .route("/user/me", get(user_controller::me))
}
