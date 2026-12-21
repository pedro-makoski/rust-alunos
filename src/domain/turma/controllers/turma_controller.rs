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
    domain::turma::{
        models::turma::{SampleTurma, TurmaPayload},
        services::turma_service,
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::{app_json::AppJson, page::Page},
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetTurmasQuery {
    #[serde(default)]
    pub nome: String,
    #[serde(default)]
    pub page_number: i64,
}

pub async fn create_turma(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    AppJson(payload): AppJson<TurmaPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let response = turma_service::create_turma(&mut conn, payload, &auth_user)?;

    let mut headers = HeaderMap::new();
    let location = format!("/turma/{}", response.id_turma);
    if let Ok(header_value) = HeaderValue::from_str(&location) {
        headers.insert(LOCATION, header_value);
    }

    Ok((StatusCode::CREATED, headers, Json(response)))
}

pub async fn get_my_turmas(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GetTurmasQuery>,
) -> Result<Json<Page<SampleTurma>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page = turma_service::get_my_turmas(&mut conn, &auth_user, &query.nome, query.page_number)?;
    Ok(Json(page))
}

pub async fn get_turma_by_id(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<Json<SampleTurma>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let sample = turma_service::get_turma_by_id(&mut conn, id, &auth_user)?;
    Ok(Json(sample))
}

pub async fn put_turma(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    AppJson(payload): AppJson<TurmaPayload>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    turma_service::put_turma(&mut conn, id, payload, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}
