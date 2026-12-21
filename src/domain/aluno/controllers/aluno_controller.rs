use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header::LOCATION},
    response::IntoResponse,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    db::{DbPool, get_dbconn},
    domain::aluno::{
        models::{
            aluno::{AlunoDetails, AlunoPayload, AlunoSample},
            nota_aluno::{GetNotaAlunoResponse, NotaAlunoPayload},
        },
        services::{aluno_notas_service, aluno_overview_service, aluno_service},
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::{app_json::AppJson, page::Page},
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetAlunosQuery {
    #[serde(default)]
    pub page_number: i64,
    #[serde(default)]
    pub search_term: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAlunoTurmaQuery {
    pub aluno_id: Uuid,
    pub turma_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotaAlunoQuery {
    pub id_aluno: Uuid,
    pub id_materia: Uuid,
    pub id_periodo: Uuid,
}

pub async fn create_aluno(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    AppJson(payload): AppJson<AlunoPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let response = aluno_service::post_aluno(&mut conn, payload, &auth_user)?;

    let mut headers = HeaderMap::new();
    let location = format!("/aluno/{}", response.id_aluno);
    if let Ok(header_value) = HeaderValue::from_str(&location) {
        headers.insert(LOCATION, header_value);
    }

    Ok((StatusCode::CREATED, headers, Json(response)))
}

pub async fn get_my_alunos(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GetAlunosQuery>,
) -> Result<Json<Page<AlunoSample>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page = aluno_service::get_alunos(
        &mut conn,
        query.page_number,
        &query.search_term,
        &auth_user,
    )?;
    Ok(Json(page))
}

pub async fn get_aluno_by_id(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<Json<AlunoSample>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let sample = aluno_service::get_aluno_by_id(&mut conn, id, &auth_user)?;
    Ok(Json(sample))
}

pub async fn update_aluno_turma(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<UpdateAlunoTurmaQuery>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    aluno_service::update_aluno_turma(&mut conn, query.aluno_id, query.turma_id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_aluno_details(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<Json<AlunoDetails>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let details = aluno_overview_service::get_aluno_details(&mut conn, id, &auth_user)?;
    Ok(Json(details))
}

pub async fn add_nota_to_aluno(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    AppJson(payload): AppJson<NotaAlunoPayload>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    aluno_notas_service::add_nota_to_aluno(&mut conn, payload, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_nota_aluno(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GetNotaAlunoQuery>,
) -> Result<Json<GetNotaAlunoResponse>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let response = aluno_notas_service::get_nota_aluno(
        &mut conn,
        query.id_aluno,
        query.id_materia,
        query.id_periodo,
        &auth_user,
    )?;
    Ok(Json(response))
}

pub async fn put_aluno(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    AppJson(payload): AppJson<AlunoPayload>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    aluno_service::put_aluno(&mut conn, payload, id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_aluno(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    aluno_service::delete_aluno(&mut conn, id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}
