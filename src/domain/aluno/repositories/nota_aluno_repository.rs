use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::aluno::models::nota_aluno::NotaAluno,
    infra::error::app_error::AppError,
    schema::nota_aluno_periodo_materia,
};

pub fn find_by_id(
    conn: &mut DbConn,
    aluno_id: Uuid,
    periodo_id: Uuid,
    materia_id: Uuid,
) -> Result<Option<NotaAluno>, AppError> {
    nota_aluno_periodo_materia::table
        .find((aluno_id, periodo_id, materia_id))
        .select(NotaAluno::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn upsert(conn: &mut DbConn, nota: &NotaAluno) -> Result<NotaAluno, AppError> {
    diesel::insert_into(nota_aluno_periodo_materia::table)
        .values(nota)
        .on_conflict((
            nota_aluno_periodo_materia::aluno_id,
            nota_aluno_periodo_materia::periodo_id,
            nota_aluno_periodo_materia::materia_id,
        ))
        .do_update()
        .set((
            nota_aluno_periodo_materia::nota.eq(nota.nota),
            nota_aluno_periodo_materia::details.eq(nota.details.clone()),
            nota_aluno_periodo_materia::updated_at.eq(nota.updated_at),
        ))
        .returning(NotaAluno::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn find_by_aluno_id(conn: &mut DbConn, aluno_id: Uuid) -> Result<Vec<NotaAluno>, AppError> {
    nota_aluno_periodo_materia::table
        .filter(nota_aluno_periodo_materia::aluno_id.eq(aluno_id))
        .select(NotaAluno::as_select())
        .load(conn)
        .map_err(AppError::from)
}

pub fn find_by_materia_id_and_periodo_id(
    conn: &mut DbConn,
    materia_id: Uuid,
    periodo_id: Uuid,
) -> Result<Vec<NotaAluno>, AppError> {
    nota_aluno_periodo_materia::table
        .filter(nota_aluno_periodo_materia::materia_id.eq(materia_id))
        .filter(nota_aluno_periodo_materia::periodo_id.eq(periodo_id))
        .select(NotaAluno::as_select())
        .load(conn)
        .map_err(AppError::from)
}

pub fn delete_by_aluno_id(conn: &mut DbConn, aluno_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(
        nota_aluno_periodo_materia::table
            .filter(nota_aluno_periodo_materia::aluno_id.eq(aluno_id)),
    )
    .execute(conn)
    .map_err(AppError::from)
}

pub fn delete_by_materia_id(conn: &mut DbConn, materia_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(
        nota_aluno_periodo_materia::table
            .filter(nota_aluno_periodo_materia::materia_id.eq(materia_id)),
    )
    .execute(conn)
    .map_err(AppError::from)
}

pub fn delete_by_periodo_id(conn: &mut DbConn, periodo_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(
        nota_aluno_periodo_materia::table
            .filter(nota_aluno_periodo_materia::periodo_id.eq(periodo_id)),
    )
    .execute(conn)
    .map_err(AppError::from)
}
