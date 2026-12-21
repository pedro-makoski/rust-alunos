use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::periodo::models::turma_periodo::TurmaPeriodo,
    infra::error::app_error::AppError,
    schema::turma_periodo,
};

pub fn save(conn: &mut DbConn, relation: &TurmaPeriodo) -> Result<usize, AppError> {
    diesel::insert_into(turma_periodo::table)
        .values(relation)
        .on_conflict_do_nothing()
        .execute(conn)
        .map_err(AppError::from)
}

pub fn find_by_ids(
    conn: &mut DbConn,
    turma_id: Uuid,
    periodo_id: Uuid,
) -> Result<Option<TurmaPeriodo>, AppError> {
    turma_periodo::table
        .find((turma_id, periodo_id))
        .select(TurmaPeriodo::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn delete_by_periodo_id(conn: &mut DbConn, periodo_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(turma_periodo::table.filter(turma_periodo::periodo_id.eq(periodo_id)))
        .execute(conn)
        .map_err(AppError::from)
}
