use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::{
        aluno::{
            models::aluno::{Aluno, AlunoPayload, AlunoSample, CreateAlunoResponse},
            repositories::{aluno_repository, nota_aluno_repository},
        },
        turma::services::turma_service,
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn post_aluno(
    conn: &mut DbConn,
    payload: AlunoPayload,
    auth_user: &AuthenticatedUser,
) -> Result<CreateAlunoResponse, AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let turma_id = payload
        .id_turma
        .ok_or_else(|| AppError::new_bad_request("O id da turma não pode ser nulo"))?;

    let turma = turma_service::validate_and_get_turma(conn, turma_id, auth_user)?;

    let now = Utc::now();
    let new_aluno = Aluno {
        id: Uuid::new_v4(),
        nome: Some(payload.nome),
        data_nascimento: Some(payload.data_nascimento),
        nome_pai: Some(payload.nome_pai),
        nome_mae: Some(payload.nome_mae),
        id_turma: Some(turma.id),
        dono: Some(auth_user.user.id),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    let saved = aluno_repository::create(conn, &new_aluno)?;
    Ok(CreateAlunoResponse { id_aluno: saved.id })
}

pub fn get_alunos(
    conn: &mut DbConn,
    page_number: i64,
    search_term: &str,
    auth_user: &AuthenticatedUser,
) -> Result<Page<AlunoSample>, AppError> {
    let (items, total) = if let Some(professor_id) = auth_user.professor_id() {
        aluno_repository::find_by_professor_id(
            conn,
            professor_id,
            search_term,
            page_number,
            PAGE_SIZE,
        )?
    } else {
        aluno_repository::find_by_dono_id_and_nome_containing(
            conn,
            auth_user.user.id,
            search_term,
            page_number,
            PAGE_SIZE,
        )?
    };

    let content = items.into_iter().map(AlunoSample::from).collect();
    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}

pub fn get_aluno_by_id(
    conn: &mut DbConn,
    aluno_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<AlunoSample, AppError> {
    let aluno = validate_and_get_aluno(conn, aluno_id, auth_user)?;
    Ok(AlunoSample::from(aluno))
}

pub fn validate_and_get_aluno(
    conn: &mut DbConn,
    aluno_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<Aluno, AppError> {
    if let Some(professor_id) = auth_user.professor_id() {
        return aluno_repository::find_by_aluno_for_teacher(conn, aluno_id, professor_id)?
            .ok_or_else(AppError::new_not_found_error);
    }

    validate_and_get_aluno_by_owner(conn, aluno_id, auth_user.user.id)
}

pub fn validate_and_get_aluno_by_owner(
    conn: &mut DbConn,
    aluno_id: Uuid,
    owner_id: Uuid,
) -> Result<Aluno, AppError> {
    let aluno = aluno_repository::find_by_id(conn, aluno_id)?
        .ok_or_else(AppError::new_not_found_error)?;

    if aluno.dono != Some(owner_id) {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    Ok(aluno)
}

pub fn update_aluno_turma(
    conn: &mut DbConn,
    aluno_id: Uuid,
    turma_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;

    let mut aluno = validate_and_get_aluno(conn, aluno_id, auth_user)?;
    let turma = turma_service::validate_and_get_turma(conn, turma_id, auth_user)?;

    aluno.id_turma = Some(turma.id);
    aluno.updated_at = Some(Utc::now());

    aluno_repository::update(conn, &aluno)?;
    Ok(())
}

pub fn put_aluno(
    conn: &mut DbConn,
    payload: AlunoPayload,
    aluno_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let mut aluno = validate_and_get_aluno(conn, aluno_id, auth_user)?;
    aluno.nome = Some(payload.nome);
    aluno.data_nascimento = Some(payload.data_nascimento);
    aluno.nome_pai = Some(payload.nome_pai);
    aluno.nome_mae = Some(payload.nome_mae);
    aluno.updated_at = Some(Utc::now());

    aluno_repository::update(conn, &aluno)?;
    Ok(())
}

pub fn delete_aluno(
    conn: &mut DbConn,
    aluno_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;

    let aluno = validate_and_get_aluno(conn, aluno_id, auth_user)?;
    nota_aluno_repository::delete_by_aluno_id(conn, aluno.id)?;
    aluno_repository::delete_by_id(conn, aluno.id)?;

    Ok(())
}
