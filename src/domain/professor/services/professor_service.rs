use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::{
        professor::{
            models::professor::{
                CreateProfessorResponse, Professor, ProfessorPayload, SampleProfessor,
            },
            repositories::professor_repository,
        },
        turma::repositories::turma_repository,
        user::{
            models::user::{User, UserPayload},
            repositories::user_repository,
            services::login_service,
        },
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn create_professor(
    conn: &mut DbConn,
    payload: ProfessorPayload,
    auth_user: &AuthenticatedUser,
) -> Result<CreateProfessorResponse, AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let email = payload
        .email
        .ok_or_else(|| AppError::new_bad_request("O email não pode ser nulo"))?;
    let senha = payload
        .senha
        .ok_or_else(|| AppError::new_bad_request("A senha não pode ser nula"))?;

    let user_payload = UserPayload {
        email,
        senha,
        data_nascimento: payload.data_nascimento,
        nome: payload.nome,
        sobrenome: payload.sobrenome,
    };

    let new_user = login_service::create_user(conn, user_payload)?;

    let now = Utc::now();
    let new_professor: Professor = Professor {
        id: Uuid::new_v4(),
        dono: auth_user.user.id,
        user_related: Some(new_user.id),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    let saved = professor_repository::create(conn, &new_professor)?;
    Ok(CreateProfessorResponse {
        professor_id: saved.id,
    })
}

pub fn find_my_professores(
    conn: &mut DbConn,
    page_number: i64,
    term: &str,
    auth_user: &AuthenticatedUser,
) -> Result<Page<SampleProfessor>, AppError> {
    auth_user.require_dono()?;

    let (items, total) = professor_repository::find_all_by_dono_id_and_nome_containing(
        conn,
        auth_user.user.id,
        term,
        page_number,
        PAGE_SIZE,
    )?;

    let content = items
        .iter()
        .map(|(prof, user)| SampleProfessor::from_parts(prof, user))
        .collect();

    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}

pub fn get_professor_by_id(
    conn: &mut DbConn,
    professor_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<SampleProfessor, AppError> {
    let (prof, user) = validate_and_get_professor(conn, professor_id, auth_user)?;
    Ok(SampleProfessor::from_parts(&prof, &user))
}

pub fn validate_and_get_professor(
    conn: &mut DbConn,
    professor_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(Professor, User), AppError> {
    auth_user.require_dono()?;

    let (prof, related_user) = professor_repository::find_by_id_with_user(conn, professor_id)?
        .ok_or_else(AppError::new_not_found_error)?;

    if prof.dono != auth_user.user.id {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    Ok((prof, related_user))
}

pub fn put_professor(
    conn: &mut DbConn,
    professor_id: Uuid,
    payload: ProfessorPayload,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let (_, mut related_user) = validate_and_get_professor(conn, professor_id, auth_user)?;
    related_user.nome = Some(payload.nome);
    related_user.sobrenome = Some(payload.sobrenome);
    related_user.data_nascimento = Some(payload.data_nascimento);
    related_user.updated_at = Some(Utc::now());

    user_repository::update(conn, &related_user)?;
    Ok(())
}

pub fn delete_professor(
    conn: &mut DbConn,
    professor_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    let (prof, related_user) = validate_and_get_professor(conn, professor_id, auth_user)?;

    let turmas_count = turma_repository::count_by_teacher_id(conn, prof.id)?;
    if turmas_count != 0 {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    professor_repository::delete_by_id(conn, prof.id)?;
    user_repository::delete_by_id(conn, related_user.id)?;

    Ok(())
}
