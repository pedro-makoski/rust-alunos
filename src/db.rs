use axum::{Json, http::StatusCode};
use diesel::{
    PgConnection,
    r2d2::{ConnectionManager, Pool, PooledConnection},
};

use crate::infra::{error::app_error::AppError, utils::env::get_value_and_stop_if_not_exists};

pub type DbPool = Pool<ConnectionManager<PgConnection>>;
pub type DbConn = PooledConnection<ConnectionManager<PgConnection>>;

pub fn create_db_pool() -> DbPool {
    let db_url: String = get_value_and_stop_if_not_exists("DATABASE_URL".to_string());

    let manager = ConnectionManager::<PgConnection>::new(db_url);

    Pool::builder()
        .build(manager)
        .expect("Fail to create pool conection with database")
}

pub fn get_dbconn(pool: DbPool) -> Result<DbConn, (StatusCode, Json<AppError>)> {
    let res: DbConn = pool.get().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AppError::new_internal_server_error(None)),
        )
    })?;

    Ok(res)
}
