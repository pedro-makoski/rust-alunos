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
    domain::professor::{
        models::professor::{ProfessorPayload, SampleProfessor},
        services::professor_service,
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::{app_json::AppJson, page::Page},
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetProfessoresQuery {
    #[serde(default)]
    pub term: String,
    #[serde(default)]
    pub page_number: i64,
}

pub async fn create_professor(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    AppJson(payload): AppJson<ProfessorPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let response = professor_service::create_professor(&mut conn, payload, &auth_user)?;

    let mut headers = HeaderMap::new();
    let location = format!("/professor/{}", response.professor_id);
    if let Ok(header_value) = HeaderValue::from_str(&location) {
        headers.insert(LOCATION, header_value);
    }

    Ok((StatusCode::CREATED, headers, Json(response)))
}

pub async fn get_my_professores(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GetProfessoresQuery>,
) -> Result<Json<Page<SampleProfessor>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page = professor_service::find_my_professores(
        &mut conn,
        query.page_number,
        &query.term,
        &auth_user,
    )?;
    Ok(Json(page))
}

pub async fn get_professor_by_id(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<Json<SampleProfessor>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let sample = professor_service::get_professor_by_id(&mut conn, id, &auth_user)?;
    Ok(Json(sample))
}

pub async fn put_professor(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    AppJson(payload): AppJson<ProfessorPayload>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    professor_service::put_professor(&mut conn, id, payload, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_professor(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    professor_service::delete_professor(&mut conn, id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}
