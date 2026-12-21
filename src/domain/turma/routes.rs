use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    db::DbPool,
    domain::turma::controllers::turma_controller,
};

pub fn turma_routes() -> Router<DbPool> {
    Router::new()
        .route("/turma/create", post(turma_controller::create_turma))
        .route("/turma", get(turma_controller::get_my_turmas))
        .route(
            "/turma/{id}",
            get(turma_controller::get_turma_by_id).put(turma_controller::put_turma),
        )
}
