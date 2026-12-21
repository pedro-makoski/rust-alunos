use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::{
        aluno::{
            models::nota_aluno::{GetNotaAlunoResponse, NotaAluno, NotaAlunoPayload},
            repositories::nota_aluno_repository,
            services::aluno_service,
        },
        materia::services::materia_service,
        periodo::services::periodo_service,
    },
    infra::{authentication::auth_user::AuthenticatedUser, error::app_error::AppError},
};

pub fn add_nota_to_aluno(
    conn: &mut DbConn,
    payload: NotaAlunoPayload,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let owner_id = auth_user.effective_owner_id();
    let aluno = aluno_service::validate_and_get_aluno_by_owner(conn, payload.id_aluno, owner_id)?;
    let periodo =
        periodo_service::validate_and_get_periodo_by_owner(conn, payload.id_periodo, owner_id)?;
    let materia = materia_service::validate_and_get_materia(conn, payload.materia_id, auth_user)?;

    let details_json = serde_json::to_value(&payload.details_nota)
        .map_err(|_| AppError::new_internal_server_error(None))?;

    let now = Utc::now();
    let nota = NotaAluno {
        nota: Some(payload.nota),
        aluno_id: aluno.id,
        periodo_id: periodo.id,
        materia_id: materia.id,
        details: Some(details_json),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    nota_aluno_repository::upsert(conn, &nota)?;
    Ok(())
}

pub fn get_nota_aluno(
    conn: &mut DbConn,
    id_aluno: Uuid,
    id_materia: Uuid,
    id_periodo: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<GetNotaAlunoResponse, AppError> {
    let owner_id = auth_user.effective_owner_id();
    let aluno = aluno_service::validate_and_get_aluno_by_owner(conn, id_aluno, owner_id)?;
    let periodo =
        periodo_service::validate_and_get_periodo_by_owner(conn, id_periodo, owner_id)?;
    let materia = materia_service::validate_and_get_materia(conn, id_materia, auth_user)?;

    let nota = nota_aluno_repository::find_by_id(conn, aluno.id, periodo.id, materia.id)?
        .ok_or_else(AppError::new_not_found_error)?;

    Ok(GetNotaAlunoResponse {
        nota: nota.nota,
        details_nota: nota.parse_details(),
    })
}
