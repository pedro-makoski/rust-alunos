use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};

use crate::{
    db::{DbPool, get_dbconn},
    domain::user::{
        models::user::{LoginPayload, MeResponse, UserPayload},
        services::login_service,
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::app_json::AppJson,
    },
};

pub async fn login(
    State(pool): State<DbPool>,
    AppJson(payload): AppJson<LoginPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let (cookie, response) = login_service::do_login(&mut conn, payload)?;

    let mut headers = HeaderMap::new();
    let cookie_value =
        HeaderValue::from_str(&cookie).map_err(|_| AppError::new_internal_server_error(None))?;
    headers.insert(SET_COOKIE, cookie_value);

    Ok((StatusCode::OK, headers, Json(response)))
}

pub async fn create_account(
    State(pool): State<DbPool>,
    AppJson(payload): AppJson<UserPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let (cookie, response) = login_service::create_account(&mut conn, payload)?;

    let mut headers = HeaderMap::new();
    let cookie_value =
        HeaderValue::from_str(&cookie).map_err(|_| AppError::new_internal_server_error(None))?;
    headers.insert(SET_COOKIE, cookie_value);

    Ok((StatusCode::OK, headers, Json(response)))
}

pub async fn deslogin(_auth_user: AuthenticatedUser) -> Result<impl IntoResponse, AppError> {
    let (cookie, response) = login_service::deslogin();

    let mut headers = HeaderMap::new();
    let cookie_value =
        HeaderValue::from_str(&cookie).map_err(|_| AppError::new_internal_server_error(None))?;
    headers.insert(SET_COOKIE, cookie_value);

    Ok((StatusCode::OK, headers, Json(response)))
}

pub async fn me(auth_user: AuthenticatedUser) -> Result<Json<MeResponse>, AppError> {
    Ok(Json(login_service::me(&auth_user)))
}
