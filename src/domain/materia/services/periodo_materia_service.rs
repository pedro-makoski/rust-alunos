use chrono::Utc;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::{
        materia::{
            models::periodo_materia::PeriodoMateria,
            repositories::periodo_materia_repository,
            services::materia_service,
        },
        periodo::services::periodo_service,
    },
    infra::{authentication::auth_user::AuthenticatedUser, error::app_error::AppError},
};

pub fn add_periodo_in_materia(
    conn: &mut DbConn,
    periodo_id: Uuid,
    materia_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;

    let materia = materia_service::validate_and_get_materia(conn, materia_id, auth_user)?;
    let periodo = periodo_service::validate_and_get_periodo(conn, periodo_id, auth_user)?;

    let now = Utc::now();
    let relation = PeriodoMateria {
        materia_id: materia.id,
        periodo_id: periodo.id,
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    periodo_materia_repository::save(conn, &relation)?;
    Ok(())
}
