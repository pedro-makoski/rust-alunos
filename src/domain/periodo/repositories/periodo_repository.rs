use diesel::dsl::count;
use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::periodo::models::periodo::Periodo,
    infra::error::app_error::AppError,
    schema::{materia, periodo, periodo_materia, turma, turma_periodo},
};

pub fn create(conn: &mut DbConn, new_periodo: &Periodo) -> Result<Periodo, AppError> {
    diesel::insert_into(periodo::table)
        .values(new_periodo)
        .returning(Periodo::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn update(conn: &mut DbConn, updated_periodo: &Periodo) -> Result<Periodo, AppError> {
    diesel::update(periodo::table.find(updated_periodo.id))
        .set(updated_periodo)
        .returning(Periodo::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn find_by_id(conn: &mut DbConn, periodo_id: Uuid) -> Result<Option<Periodo>, AppError> {
    periodo::table
        .find(periodo_id)
        .select(Periodo::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn delete_by_id(conn: &mut DbConn, periodo_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(periodo::table.find(periodo_id))
        .execute(conn)
        .map_err(AppError::from)
}

pub fn find_by_dono_id_order_by_fim_desc(
    conn: &mut DbConn,
    dono_id: Uuid,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Periodo>, i64), AppError> {
    let offset = page_number.max(0) * page_size;

    let total: i64 = periodo::table
        .filter(periodo::dono.eq(dono_id))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = periodo::table
        .filter(periodo::dono.eq(dono_id))
        .order(periodo::fim.desc())
        .select(Periodo::as_select())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_professor_id(
    conn: &mut DbConn,
    professor_id: Uuid,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Periodo>, i64), AppError> {
    let offset = page_number.max(0) * page_size;

    let total: i64 = turma_periodo::table
        .inner_join(periodo::table.on(turma_periodo::periodo_id.eq(periodo::id)))
        .inner_join(turma::table.on(turma_periodo::turma_id.eq(turma::id)))
        .inner_join(materia::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .select(count(periodo::id).aggregate_distinct())
        .first(conn)
        .map_err(AppError::from)?;

    let items = turma_periodo::table
        .inner_join(periodo::table.on(turma_periodo::periodo_id.eq(periodo::id)))
        .inner_join(turma::table.on(turma_periodo::turma_id.eq(turma::id)))
        .inner_join(materia::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .select(Periodo::as_select())
        .distinct()
        .order(periodo::fim.desc())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_periodo_id_and_professor_id(
    conn: &mut DbConn,
    periodo_id: Uuid,
    professor_id: Uuid,
) -> Result<Option<Periodo>, AppError> {
    turma_periodo::table
        .inner_join(periodo::table.on(turma_periodo::periodo_id.eq(periodo::id)))
        .inner_join(turma::table.on(turma_periodo::turma_id.eq(turma::id)))
        .inner_join(materia::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(periodo::id.eq(periodo_id))
        .select(Periodo::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_materia_id(
    conn: &mut DbConn,
    materia_id: Uuid,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Periodo>, i64), AppError> {
    let offset = page_number.max(0) * page_size;

    let total: i64 = periodo_materia::table
        .inner_join(periodo::table.on(periodo_materia::periodo_id.eq(periodo::id)))
        .filter(periodo_materia::materia_id.eq(materia_id))
        .select(count(periodo::id).aggregate_distinct())
        .first(conn)
        .map_err(AppError::from)?;

    let items = periodo_materia::table
        .inner_join(periodo::table.on(periodo_materia::periodo_id.eq(periodo::id)))
        .filter(periodo_materia::materia_id.eq(materia_id))
        .select(Periodo::as_select())
        .distinct()
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}
