use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::{
        aluno::repositories::nota_aluno_repository,
        materia::repositories::periodo_materia_repository,
        periodo::{
            models::periodo::{CreatePeriodoResponse, Periodo, PeriodoPayload, PeriodoSample},
            repositories::{periodo_repository, turma_periodo_repository},
        },
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn post_periodo(
    conn: &mut DbConn,
    payload: PeriodoPayload,
    auth_user: &AuthenticatedUser,
) -> Result<CreatePeriodoResponse, AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let now = Utc::now();
    let new_periodo = Periodo {
        id: Uuid::new_v4(),
        tipo: Some(payload.tipo_periodo.as_str().to_string()),
        inicio: Some(payload.inicio),
        fim: Some(payload.fim),
        dono: Some(auth_user.user.id),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    let saved = periodo_repository::create(conn, &new_periodo)?;
    Ok(CreatePeriodoResponse {
        id_periodo: saved.id,
    })
}

pub fn get_my_periodos(
    conn: &mut DbConn,
    page_number: i64,
    auth_user: &AuthenticatedUser,
) -> Result<Page<PeriodoSample>, AppError> {
    let (items, total) = if let Some(professor_id) = auth_user.professor_id() {
        periodo_repository::find_by_professor_id(conn, professor_id, page_number, PAGE_SIZE)?
    } else {
        periodo_repository::find_by_dono_id_order_by_fim_desc(
            conn,
            auth_user.user.id,
            page_number,
            PAGE_SIZE,
        )?
    };

    let content = items.into_iter().map(PeriodoSample::from).collect();
    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}

pub fn get_periodo_by_id(
    conn: &mut DbConn,
    periodo_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<PeriodoSample, AppError> {
    let periodo = validate_and_get_periodo(conn, periodo_id, auth_user)?;
    Ok(PeriodoSample::from(periodo))
}

pub fn validate_and_get_periodo(
    conn: &mut DbConn,
    periodo_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<Periodo, AppError> {
    if let Some(professor_id) = auth_user.professor_id() {
        return periodo_repository::find_by_periodo_id_and_professor_id(
            conn,
            periodo_id,
            professor_id,
        )?
        .ok_or_else(AppError::new_not_found_error);
    }

    validate_and_get_periodo_by_owner(conn, periodo_id, auth_user.user.id)
}

pub fn validate_and_get_periodo_by_owner(
    conn: &mut DbConn,
    periodo_id: Uuid,
    owner_id: Uuid,
) -> Result<Periodo, AppError> {
    let periodo = periodo_repository::find_by_id(conn, periodo_id)?
        .ok_or_else(AppError::new_not_found_error)?;

    if periodo.dono != Some(owner_id) {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    Ok(periodo)
}

pub fn put_periodo(
    conn: &mut DbConn,
    periodo_id: Uuid,
    payload: PeriodoPayload,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let mut periodo = validate_and_get_periodo(conn, periodo_id, auth_user)?;
    periodo.inicio = Some(payload.inicio);
    periodo.fim = Some(payload.fim);
    periodo.tipo = Some(payload.tipo_periodo.as_str().to_string());
    periodo.updated_at = Some(Utc::now());

    periodo_repository::update(conn, &periodo)?;
    Ok(())
}

pub fn delete_periodo_by_id(
    conn: &mut DbConn,
    periodo_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;
    let periodo = validate_and_get_periodo(conn, periodo_id, auth_user)?;

    turma_periodo_repository::delete_by_periodo_id(conn, periodo.id)?;
    periodo_materia_repository::delete_by_periodo_id(conn, periodo.id)?;
    nota_aluno_repository::delete_by_periodo_id(conn, periodo.id)?;
    periodo_repository::delete_by_id(conn, periodo.id)?;

    Ok(())
}
