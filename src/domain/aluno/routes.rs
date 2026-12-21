use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::{
    db::DbPool,
    domain::aluno::controllers::aluno_controller,
};

pub fn aluno_routes() -> Router<DbPool> {
    Router::new()
        .route("/aluno/create", post(aluno_controller::create_aluno))
        .route("/aluno", get(aluno_controller::get_my_alunos))
        .route(
            "/aluno/{id}",
            get(aluno_controller::get_aluno_by_id)
                .put(aluno_controller::put_aluno)
                .delete(aluno_controller::delete_aluno),
        )
        .route("/aluno/turma/change", patch(aluno_controller::update_aluno_turma))
        .route("/aluno/overview/{id}", get(aluno_controller::get_aluno_details))
        .route(
            "/aluno/nota-aluno/create",
            post(aluno_controller::add_nota_to_aluno),
        )
        .route(
            "/aluno/nota-aluno/details",
            get(aluno_controller::get_nota_aluno),
        )
}
