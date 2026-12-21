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
    domain::{
        aluno::{models::nota_aluno::GridNotas, services::turma_grade_notas_service},
        materia::{
            models::materia::{MateriaPayload, MateriaSample},
            services::{find_my_alunos_service, materia_service, periodo_materia_service},
        },
        periodo::models::periodo::PeriodoSample,
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::{app_json::AppJson, page::Page},
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMateriasQuery {
    #[serde(default)]
    pub term: String,
    #[serde(default)]
    pub page_number: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeTurmaQuery {
    pub turma_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridNotasQuery {
    pub periodo_id: Uuid,
    pub materia_id: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridPeriodosQuery {
    pub id_materia: Uuid,
    #[serde(default)]
    pub page_number: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageQuery {
    #[serde(default)]
    pub page_number: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddPeriodoQuery {
    pub periodo_id: Uuid,
}

pub async fn create_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    AppJson(payload): AppJson<MateriaPayload>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = get_dbconn(pool)?;
    let response = materia_service::post_materia(&mut conn, payload, &auth_user)?;

    let mut headers = HeaderMap::new();
    let location = format!("/materia/{}", response.materia_id);
    if let Ok(header_value) = HeaderValue::from_str(&location) {
        headers.insert(LOCATION, header_value);
    }

    Ok((StatusCode::CREATED, headers, Json(response)))
}

pub async fn get_my_materias(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GetMateriasQuery>,
) -> Result<Json<Page<MateriaSample>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page =
        materia_service::find_my_materias(&mut conn, query.page_number, &query.term, &auth_user)?;
    Ok(Json(page))
}

pub async fn get_materia_by_id(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<Json<MateriaSample>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let sample = materia_service::get_by_materia_id(&mut conn, id, &auth_user)?;
    Ok(Json(sample))
}

pub async fn change_turma_in_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(materia_id): Path<Uuid>,
    Query(query): Query<ChangeTurmaQuery>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    materia_service::change_turma_in_materia(&mut conn, query.turma_id, materia_id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_notas_of_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GridNotasQuery>,
) -> Result<Json<GridNotas>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let grid = turma_grade_notas_service::get_notas_of_materia(
        &mut conn,
        query.materia_id,
        query.periodo_id,
        &auth_user,
    )?;
    Ok(Json(grid))
}

pub async fn get_periodos_of_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Query(query): Query<GridPeriodosQuery>,
) -> Result<Json<Page<PeriodoSample>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page = turma_grade_notas_service::get_periodos_of_materia(
        &mut conn,
        query.id_materia,
        query.page_number,
        &auth_user,
    )?;
    Ok(Json(page))
}

pub async fn get_materias_of_aluno(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(aluno_id): Path<Uuid>,
    Query(query): Query<PageQuery>,
) -> Result<Json<Page<MateriaSample>>, AppError> {
    let mut conn = get_dbconn(pool)?;
    let page = find_my_alunos_service::get_materias_of_aluno(
        &mut conn,
        aluno_id,
        query.page_number,
        &auth_user,
    )?;
    Ok(Json(page))
}

pub async fn add_periodo_in_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(materia_id): Path<Uuid>,
    Query(query): Query<AddPeriodoQuery>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    periodo_materia_service::add_periodo_in_materia(
        &mut conn,
        query.periodo_id,
        materia_id,
        &auth_user,
    )?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn put_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    AppJson(payload): AppJson<MateriaPayload>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    materia_service::put_materia_by_id(&mut conn, payload, id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_materia(
    State(pool): State<DbPool>,
    auth_user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut conn = get_dbconn(pool)?;
    materia_service::delete_materia_by_id(&mut conn, id, &auth_user)?;
    Ok(StatusCode::NO_CONTENT)
}
