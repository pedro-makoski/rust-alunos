use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    db::DbPool,
    domain::professor::controllers::professor_controller,
};

pub fn professor_routes() -> Router<DbPool> {
    Router::new()
        .route("/professor/create", post(professor_controller::create_professor))
        .route("/professor", get(professor_controller::get_my_professores))
        .route(
            "/professor/{id}",
            get(professor_controller::get_professor_by_id)
                .put(professor_controller::put_professor)
                .delete(professor_controller::delete_professor),
        )
}
