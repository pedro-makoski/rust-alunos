use diesel::dsl::count;
use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::turma::models::turma::Turma,
    infra::error::app_error::AppError,
    schema::{materia, turma},
};

pub fn create(conn: &mut DbConn, new_turma: &Turma) -> Result<Turma, AppError> {
    diesel::insert_into(turma::table)
        .values(new_turma)
        .returning(Turma::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn update(conn: &mut DbConn, updated_turma: &Turma) -> Result<Turma, AppError> {
    diesel::update(turma::table.find(updated_turma.id))
        .set(updated_turma)
        .returning(Turma::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn find_by_id(conn: &mut DbConn, turma_id: Uuid) -> Result<Option<Turma>, AppError> {
    turma::table
        .find(turma_id)
        .select(Turma::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_all_by_dono_id_and_nome_containing(
    conn: &mut DbConn,
    dono_id: Uuid,
    term: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Turma>, i64), AppError> {
    let pattern = format!("%{}%", term);
    let offset = page_number.max(0) * page_size;

    let total: i64 = turma::table
        .filter(turma::dono.eq(dono_id))
        .filter(turma::nome.like(&pattern))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = turma::table
        .filter(turma::dono.eq(dono_id))
        .filter(turma::nome.like(&pattern))
        .select(Turma::as_select())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_teacher_id_and_nome(
    conn: &mut DbConn,
    professor_id: Uuid,
    nome: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Turma>, i64), AppError> {
    let pattern = format!("%{}%", nome);
    let offset = page_number.max(0) * page_size;

    let total: i64 = materia::table
        .inner_join(turma::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(turma::nome.ilike(&pattern))
        .select(count(turma::id).aggregate_distinct())
        .first(conn)
        .map_err(AppError::from)?;

    let items = materia::table
        .inner_join(turma::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(turma::nome.ilike(&pattern))
        .select(Turma::as_select())
        .distinct()
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_turma_for_teacher(
    conn: &mut DbConn,
    turma_id: Uuid,
    professor_id: Uuid,
) -> Result<Option<Turma>, AppError> {
    materia::table
        .inner_join(turma::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(turma::id.eq(turma_id))
        .select(Turma::as_select())
        .distinct()
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn count_by_teacher_id(conn: &mut DbConn, professor_id: Uuid) -> Result<i64, AppError> {
    materia::table
        .inner_join(turma::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .select(count(turma::id).aggregate_distinct())
        .first(conn)
        .map_err(AppError::from)
}
