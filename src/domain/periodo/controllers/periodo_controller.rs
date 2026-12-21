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
    domain::periodo::{
        models::periodo::{PeriodoPayload, PeriodoSample},
        services::{periodo_service, turma_periodo_service},
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::{app_json::AppJson, page::Page},
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPeriodosQuery {
    #[serde(default)]
    pub page_number: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddTurmaInPeriodoQuery {
    pub turma_id: Uuid,
}

pub async fn create_periodo(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    AppJson(payload): AppJson<PeriodoPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let response = periodo_service::post_periodo(&mut conn, payload, &auth_user)?;

    let mut headers = HeaderMap::new();
    let location = format!("/periodo/{}", response.id_periodo);
    if let Ok(header_value) = HeaderValue::from_str(&location) {
        headers.insert(LOCATION, header_value);
    }

    Ok((StatusCode::CREATED, headers, Json(response)))
}

pub async fn get_my_periodos(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GetPeriodosQuery>,
) -> Result<Json<Page<PeriodoSample>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page = periodo_service::get_my_periodos(&mut conn, query.page_number, &auth_user)?;
    Ok(Json(page))
}

pub async fn get_periodo_by_id(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<Json<PeriodoSample>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let sample = periodo_service::get_periodo_by_id(&mut conn, id, &auth_user)?;
    Ok(Json(sample))
}

pub async fn add_turma_in_periodo(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(periodo_id): Path<Uuid>,
    Query(query): Query<AddTurmaInPeriodoQuery>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    turma_periodo_service::add_turma_in_periodo(&mut conn, query.turma_id, periodo_id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn put_periodo(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    AppJson(payload): AppJson<PeriodoPayload>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    periodo_service::put_periodo(&mut conn, id, payload, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_periodo(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    periodo_service::delete_periodo_by_id(&mut conn, id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}
