use diesel::dsl::count;
use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::aluno::models::aluno::Aluno,
    infra::error::app_error::AppError,
    schema::{aluno, materia, turma},
};

pub fn create(conn: &mut DbConn, new_aluno: &Aluno) -> Result<Aluno, AppError> {
    diesel::insert_into(aluno::table)
        .values(new_aluno)
        .returning(Aluno::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn update(conn: &mut DbConn, updated_aluno: &Aluno) -> Result<Aluno, AppError> {
    diesel::update(aluno::table.find(updated_aluno.id))
        .set(updated_aluno)
        .returning(Aluno::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn find_by_id(conn: &mut DbConn, aluno_id: Uuid) -> Result<Option<Aluno>, AppError> {
    aluno::table
        .find(aluno_id)
        .select(Aluno::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn delete_by_id(conn: &mut DbConn, aluno_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(aluno::table.find(aluno_id))
        .execute(conn)
        .map_err(AppError::from)
}

pub fn find_by_dono_id_and_nome_containing(
    conn: &mut DbConn,
    dono_id: Uuid,
    nome: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Aluno>, i64), AppError> {
    let pattern = format!("%{}%", nome);
    let offset = page_number.max(0) * page_size;

    let total: i64 = aluno::table
        .filter(aluno::dono.eq(dono_id))
        .filter(aluno::nome.like(&pattern))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = aluno::table
        .filter(aluno::dono.eq(dono_id))
        .filter(aluno::nome.like(&pattern))
        .select(Aluno::as_select())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_professor_id(
    conn: &mut DbConn,
    professor_id: Uuid,
    nome: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Aluno>, i64), AppError> {
    let pattern = format!("%{}%", nome);
    let offset = page_number.max(0) * page_size;

    let total: i64 = aluno::table
        .inner_join(turma::table.on(aluno::id_turma.eq(turma::id.nullable())))
        .inner_join(materia::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(aluno::nome.ilike(&pattern))
        .select(count(aluno::id).aggregate_distinct())
        .first(conn)
        .map_err(AppError::from)?;

    let items = aluno::table
        .inner_join(turma::table.on(aluno::id_turma.eq(turma::id.nullable())))
        .inner_join(materia::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(aluno::nome.ilike(&pattern))
        .select(Aluno::as_select())
        .distinct()
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_aluno_for_teacher(
    conn: &mut DbConn,
    aluno_id: Uuid,
    professor_id: Uuid,
) -> Result<Option<Aluno>, AppError> {
    aluno::table
        .inner_join(turma::table.on(aluno::id_turma.eq(turma::id.nullable())))
        .inner_join(materia::table.on(materia::turma.eq(turma::id.nullable())))
        .filter(materia::professor.eq(professor_id))
        .filter(aluno::id.eq(aluno_id))
        .select(Aluno::as_select())
        .distinct()
        .first(conn)
        .optional()
        .map_err(AppError::from)
}
