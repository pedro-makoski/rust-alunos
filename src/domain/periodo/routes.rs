use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::{
    db::DbPool,
    domain::periodo::controllers::periodo_controller,
};

pub fn periodo_routes() -> Router<DbPool> {
    Router::new()
        .route("/periodo/create", post(periodo_controller::create_periodo))
        .route("/periodo", get(periodo_controller::get_my_periodos))
        .route(
            "/periodo/{id}",
            get(periodo_controller::get_periodo_by_id)
                .put(periodo_controller::put_periodo)
                .delete(periodo_controller::delete_periodo),
        )
        .route(
            "/periodo/add-turma-in-periodo/{periodo_id}",
            patch(periodo_controller::add_turma_in_periodo),
        )
}
