pub mod db;
pub mod domain;
pub mod infra;
pub mod schema;

use axum::Router;

use crate::{
    db::DbPool,
    domain::{
        aluno::routes::aluno_routes,
        materia::routes::materia_routes,
        periodo::routes::periodo_routes,
        professor::routes::professor_routes,
        turma::routes::turma_routes,
        user::routes::user_routes,
    },
    infra::utils::cors::build_cors_layer,
};

pub fn build_app(db_pool: DbPool) -> Router {
    Router::new()
        .merge(user_routes())
        .merge(turma_routes())
        .merge(professor_routes())
        .merge(periodo_routes())
        .merge(materia_routes())
        .merge(aluno_routes())
        .layer(build_cors_layer())
        .with_state(db_pool)
}
