use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::user::models::user::User,
    infra::error::app_error::AppError,
    schema::users,
};

pub fn find_by_id(conn: &mut DbConn, user_id: Uuid) -> Result<Option<User>, AppError> {
    users::table
        .find(user_id)
        .select(User::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn find_by_email(conn: &mut DbConn, user_email: &str) -> Result<Option<User>, AppError> {
    users::table
        .filter(users::email.eq(user_email))
        .select(User::as_select())
        .first(conn)
        .optional()
        .map_err(AppError::from)
}

pub fn create(conn: &mut DbConn, new_user: &User) -> Result<User, AppError> {
    diesel::insert_into(users::table)
        .values(new_user)
        .returning(User::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn update(conn: &mut DbConn, updated_user: &User) -> Result<User, AppError> {
    diesel::update(users::table.find(updated_user.id))
        .set(updated_user)
        .returning(User::as_returning())
        .get_result(conn)
        .map_err(AppError::from)
}

pub fn delete_by_id(conn: &mut DbConn, user_id: Uuid) -> Result<usize, AppError> {
    diesel::delete(users::table.find(user_id))
        .execute(conn)
        .map_err(AppError::from)
}
