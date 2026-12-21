use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::{
        aluno::repositories::nota_aluno_repository,
        materia::{
            models::materia::{CreateMateriaResponse, Materia, MateriaPayload, MateriaSample},
            repositories::{materia_repository, periodo_materia_repository},
        },
        professor::{
            models::professor::SampleProfessor,
            repositories::professor_repository,
            services::professor_service,
        },
        turma::{
            models::turma::SampleTurma,
            repositories::turma_repository,
            services::turma_service,
        },
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn post_materia(
    conn: &mut DbConn,
    payload: MateriaPayload,
    auth_user: &AuthenticatedUser,
) -> Result<CreateMateriaResponse, AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let turma = turma_service::validate_and_get_turma(conn, payload.turma_id, auth_user)?;
    let (professor, _) =
        professor_service::validate_and_get_professor(conn, payload.professor_id, auth_user)?;

    let now = Utc::now();
    let new_materia = Materia {
        id: Uuid::new_v4(),
        nome: Some(payload.nome),
        professor: Some(professor.id),
        turma: Some(turma.id),
        dono: Some(auth_user.user.id),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    let saved = materia_repository::create(conn, &new_materia)?;
    Ok(CreateMateriaResponse {
        materia_id: saved.id,
    })
}

pub fn change_turma_in_materia(
    conn: &mut DbConn,
    turma_id: Uuid,
    materia_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;

    let mut materia = validate_and_get_materia(conn, materia_id, auth_user)?;
    let turma = turma_service::validate_and_get_turma(conn, turma_id, auth_user)?;

    materia.turma = Some(turma.id);
    materia.updated_at = Some(Utc::now());

    materia_repository::update(conn, &materia)?;
    Ok(())
}

pub fn find_my_materias(
    conn: &mut DbConn,
    page_number: i64,
    term: &str,
    auth_user: &AuthenticatedUser,
) -> Result<Page<MateriaSample>, AppError> {
    let (items, total) = if let Some(professor_id) = auth_user.professor_id() {
        materia_repository::find_by_professor_id_and_nome_containing(
            conn,
            professor_id,
            term,
            page_number,
            PAGE_SIZE,
        )?
    } else {
        materia_repository::find_by_dono_id_and_nome_containing(
            conn,
            auth_user.user.id,
            term,
            page_number,
            PAGE_SIZE,
        )?
    };

    let mut content = Vec::with_capacity(items.len());
    for item in items {
        content.push(build_materia_sample(conn, item)?);
    }

    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}

pub fn get_by_materia_id(
    conn: &mut DbConn,
    materia_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<MateriaSample, AppError> {
    let materia = validate_and_get_materia(conn, materia_id, auth_user)?;
    build_materia_sample(conn, materia)
}

pub fn validate_and_get_materia(
    conn: &mut DbConn,
    materia_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<Materia, AppError> {
    if let Some(professor_id) = auth_user.professor_id() {
        return materia_repository::find_by_id_and_professor_id(conn, materia_id, professor_id)?
            .ok_or_else(AppError::new_not_found_error);
    }

    let materia = materia_repository::find_by_id(conn, materia_id)?
        .ok_or_else(AppError::new_not_found_error)?;

    if materia.dono != Some(auth_user.user.id) {
        return Err(AppError::new_forbidden("Você não tem permissão para isso"));
    }

    Ok(materia)
}

pub fn put_materia_by_id(
    conn: &mut DbConn,
    payload: MateriaPayload,
    materia_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    let mut materia = validate_and_get_materia(conn, materia_id, auth_user)?;
    let turma = turma_service::validate_and_get_turma(conn, payload.turma_id, auth_user)?;
    let (professor, _) =
        professor_service::validate_and_get_professor(conn, payload.professor_id, auth_user)?;

    materia.nome = Some(payload.nome);
    materia.turma = Some(turma.id);
    materia.professor = Some(professor.id);
    materia.updated_at = Some(Utc::now());

    materia_repository::update(conn, &materia)?;
    Ok(())
}

pub fn delete_materia_by_id(
    conn: &mut DbConn,
    materia_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;
    let materia = validate_and_get_materia(conn, materia_id, auth_user)?;

    nota_aluno_repository::delete_by_materia_id(conn, materia.id)?;
    periodo_materia_repository::delete_by_materia_id(conn, materia.id)?;
    materia_repository::delete_by_id(conn, materia.id)?;

    Ok(())
}

pub fn build_materia_sample(conn: &mut DbConn, materia: Materia) -> Result<MateriaSample, AppError> {
    let professor_id = materia
        .professor
        .ok_or_else(AppError::new_not_found_error)?;
    let turma_id = materia.turma.ok_or_else(AppError::new_not_found_error)?;

    let (professor, user) = professor_repository::find_by_id_with_user(conn, professor_id)?
        .ok_or_else(AppError::new_not_found_error)?;
    let turma = turma_repository::find_by_id(conn, turma_id)?
        .ok_or_else(AppError::new_not_found_error)?;

    Ok(MateriaSample {
        id_materia: materia.id,
        nome: materia.nome,
        sample_professor: SampleProfessor::from_parts(&professor, &user),
        sample_turma: SampleTurma::from(turma),
    })
}
