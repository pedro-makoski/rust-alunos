use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::turma::{
        models::turma::{CreateTurmaResponse, SampleTurma, Turma, TurmaPayload},
        repositories::turma_repository,
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn create_turma(
    conn: &mut DbConn,
    payload: TurmaPayload,
    auth_user: &AuthenticatedUser,
) -> Result<CreateTurmaResponse, AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let now = Utc::now();
    let new_turma = Turma {
        id: Uuid::new_v4(),
        nome: Some(payload.nome),
        tipo: Some(payload.tipo_turma.as_str().to_string()),
        tamanho_maximo: Some(payload.tamanho_maximo),
        dono: Some(auth_user.user.id),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    let saved = turma_repository::create(conn, &new_turma)?;
    Ok(CreateTurmaResponse { id_turma: saved.id })
}

pub fn get_my_turmas(
    conn: &mut DbConn,
    auth_user: &AuthenticatedUser,
    term: &str,
    page_number: i64,
) -> Result<Page<SampleTurma>, AppError> {
    let (items, total) = if let Some(professor_id) = auth_user.professor_id() {
        turma_repository::find_by_teacher_id_and_nome(conn, professor_id, term, page_number, PAGE_SIZE)?
    } else {
        turma_repository::find_all_by_dono_id_and_nome_containing(
            conn,
            auth_user.user.id,
            term,
            page_number,
            PAGE_SIZE,
        )?
    };

    let content = items.into_iter().map(SampleTurma::from).collect();
    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}

pub fn get_turma_by_id(
    conn: &mut DbConn,
    turma_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<SampleTurma, AppError> {
    let turma = validate_and_get_turma(conn, turma_id, auth_user)?;
    Ok(SampleTurma::from(turma))
}

pub fn validate_and_get_turma(
    conn: &mut DbConn,
    turma_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<Turma, AppError> {
    if let Some(professor_id) = auth_user.professor_id() {
        return turma_repository::find_by_turma_for_teacher(conn, turma_id, professor_id)?
            .ok_or_else(AppError::new_not_found_error);
    }

    let turma = turma_repository::find_by_id(conn, turma_id)?
        .ok_or_else(AppError::new_not_found_error)?;

    if turma.dono != Some(auth_user.user.id) {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    Ok(turma)
}

pub fn put_turma(
    conn: &mut DbConn,
    turma_id: Uuid,
    payload: TurmaPayload,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let mut turma = validate_and_get_turma(conn, turma_id, auth_user)?;
    turma.nome = Some(payload.nome);
    turma.tipo = Some(payload.tipo_turma.as_str().to_string());
    turma.tamanho_maximo = Some(payload.tamanho_maximo);
    turma.updated_at = Some(Utc::now());

    turma_repository::update(conn, &turma)?;
    Ok(())
}
