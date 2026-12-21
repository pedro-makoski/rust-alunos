use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::{professor::models::professor::Professor, user::models::user::User},
    infra::error::app_error::AppError,
    schema::{professor, users},
};

pub fn create(conn: &mut DbConn, new_professor: &Professor) -> Result<Professor, AppError> {
    diesel::insert_into(professor::table)
        .values(new_professor)
        .returning(Professor::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn find_by_id(conn: &mut DbConn, professor_id: Uuid) -> Result<Option<Professor>, AppError> {
    professor::table
        .find(professor_id)
        .select(Professor::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_id_with_user(
    conn: &mut DbConn,
    professor_id: Uuid,
) -> Result<Option<(Professor, User)>, AppError> {
    professor::table
        .inner_join(users::table.on(professor::user_related.eq(users::id.nullable())))
        .filter(professor::id.eq(professor_id))
        .select((Professor::as_select(), User::as_select()))
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_user_related(
    conn: &mut DbConn,
    user_id: Uuid,
) -> Result<Option<Professor>, AppError> {
    professor::table
        .filter(professor::user_related.eq(user_id))
        .select(Professor::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_all_by_dono_id_and_nome_containing(
    conn: &mut DbConn,
    dono_id: Uuid,
    nome: &str,
    page_number: i64,
    page_size: i64,
) -> Result<(Vec<(Professor, User)>, i64), AppError> {
    let pattern = format!("%{}%", nome);
    let offset = page_number.max(0) * page_size;

    let total: i64 = professor::table
        .inner_join(users::table.on(professor::user_related.eq(users::id.nullable())))
        .filter(professor::dono.eq(dono_id))
        .filter(users::nome.like(&pattern))
        .count()
        .get_result(conn)
        .map_err(AppError::from)?;

    let items = professor::table
        .inner_join(users::table.on(professor::user_related.eq(users::id.nullable())))
        .filter(professor::dono.eq(dono_id))
        .filter(users::nome.like(&pattern))
        .select((Professor::as_select(), User::as_select()))
        .limit(page_size)
        .offset(offset)
        .load(conn)
        .map_err(AppError::from)?;

    Ok((items, total))
}

pub fn delete_by_id(conn: &mut DbConn, professor_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(professor::table.find(professor_id))
        .execute(conn)
        .map_err(AppError::from)
}
