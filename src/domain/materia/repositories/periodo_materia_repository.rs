use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::materia::models::periodo_materia::PeriodoMateria,
    infra::error::app_error::AppError,
    schema::periodo_materia,
};

pub fn save(conn: &mut DbConn, relation: &PeriodoMateria) -> Result<usize, AppError> {
    diesel::insert_into(periodo_materia::table)
        .values(relation)
        .on_conflict_do_nothing()
        .execute(conn)
        .map_err(AppError::from)
}

pub fn delete_by_materia_id(conn: &mut DbConn, materia_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(periodo_materia::table.filter(periodo_materia::materia_id.eq(materia_id)))
        .execute(conn)
        .map_err(AppError::from)
}

pub fn delete_by_periodo_id(conn: &mut DbConn, periodo_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(periodo_materia::table.filter(periodo_materia::periodo_id.eq(periodo_id)))
        .execute(conn)
        .map_err(AppError::from)
}
