use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::materia::models::materia::Materia,
    infra::error::app_error::AppError,
    schema::{aluno, materia, turma},
};

pub fn create(conn: &mut DbConn, new_materia: &Materia) -> Result<Materia, AppError> {
    diesel::insert_into(materia::table)
        .values(new_materia)
        .returning(Materia::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn update(conn: &mut DbConn, updated_materia: &Materia) -> Result<Materia, AppError> {
    diesel::update(materia::table.find(updated_materia.id))
        .set(updated_materia)
        .returning(Materia::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn find_by_id(conn: &mut DbConn, materia_id: Uuid) -> Result<Option<Materia>, AppError> {
    materia::table
        .find(materia_id)
        .select(Materia::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_id_and_professor_id(
    conn: &mut DbConn,
    materia_id: Uuid,
    professor_id: Uuid,
) -> Result<Option<Materia>, AppError> {
    materia::table
        .filter(materia::id.eq(materia_id))
        .filter(materia::professor.eq(professor_id))
        .select(Materia::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_dono_id_and_nome_containing(
    conn: &mut DbConn,
    dono_id: Uuid,
    nome: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Materia>, i64), AppError> {
    let pattern = format!("%{}%", nome);
    let offset = page_number.max(0) * page_size;

    let total: i64 = materia::table
        .filter(materia::dono.eq(dono_id))
        .filter(materia::nome.like(&pattern))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = materia::table
        .filter(materia::dono.eq(dono_id))
        .filter(materia::nome.like(&pattern))
        .select(Materia::as_select())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_by_professor_id_and_nome_containing(
    conn: &mut DbConn,
    professor_id: Uuid,
    nome: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Materia>, i64), AppError> {
    let pattern = format!("%{}%", nome);
    let offset = page_number.max(0) * page_size;

    let total: i64 = materia::table
        .filter(materia::professor.eq(professor_id))
        .filter(materia::nome.like(&pattern))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = materia::table
        .filter(materia::professor.eq(professor_id))
        .filter(materia::nome.like(&pattern))
        .select(Materia::as_select())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn find_materias_of_aluno(
    conn: &mut DbConn,
    aluno_id: Uuid,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<Materia>, i64), AppError> {
    let offset = page_number.max(0) * page_size;

    let total: i64 = materia::table
        .inner_join(turma::table.on(materia::turma.eq(turma::id.nullable())))
        .inner_join(aluno::table.on(aluno::id_turma.eq(turma::id.nullable())))
        .filter(aluno::id.eq(aluno_id))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = materia::table
        .inner_join(turma::table.on(materia::turma.eq(turma::id.nullable())))
        .inner_join(aluno::table.on(aluno::id_turma.eq(turma::id.nullable())))
        .filter(aluno::id.eq(aluno_id))
        .select(Materia::as_select())
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn delete_by_id(conn: &mut DbConn, materia_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(materia::table.find(materia_id))
        .execute(conn)
        .map_err(AppError::from)
}
