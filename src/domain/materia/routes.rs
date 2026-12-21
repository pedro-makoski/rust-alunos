use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::{
    db::DbPool,
    domain::materia::controllers::materia_controller,
};

pub fn materia_routes() -> Router<DbPool> {
    Router::new()
        .route("/materia/create", post(materia_controller::create_materia))
        .route("/materia", get(materia_controller::get_my_materias))
        .route(
            "/materia/{id}",
            get(materia_controller::get_materia_by_id)
                .put(materia_controller::put_materia)
                .delete(materia_controller::delete_materia),
        )
        .route(
            "/materia/change-turma-materia/{materia_id}",
            patch(materia_controller::change_turma_in_materia),
        )
        .route(
            "/materia/grid-materias/get",
            get(materia_controller::get_notas_of_materia),
        )
        .route(
            "/materia/grid-materia/get-periodos",
            get(materia_controller::get_periodos_of_materia),
        )
        .route(
            "/materia/materias-of-aluno/{aluno_id}",
            get(materia_controller::get_materias_of_aluno),
        )
        .route(
            "/materia/add-periodo-in-materia/{materia_id}",
            patch(materia_controller::add_periodo_in_materia),
        )
}
