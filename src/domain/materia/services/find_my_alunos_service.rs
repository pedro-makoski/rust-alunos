use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::{
        aluno::services::aluno_service,
        materia::{
            models::materia::MateriaSample,
            repositories::materia_repository,
            services::materia_service,
        },
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn get_materias_of_aluno(
    conn: &mut DbConn,
    aluno_id: Uuid,
    page_number: i64,
    auth_user: &AuthenticatedUser,
) -> Result<Page<MateriaSample>, AppError> {
    auth_user.require_dono()?;

    let aluno = aluno_service::validate_and_get_aluno(conn, aluno_id, auth_user)?;
    if aluno.dono != Some(auth_user.user.id) {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    let (items, total) =
        materia_repository::find_materias_of_aluno(conn, aluno.id, page_number, PAGE_SIZE)?;

    let mut content = Vec::with_capacity(items.len());
    for item in items {
        content.push(materia_service::build_materia_sample(conn, item)?);
    }

    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}
