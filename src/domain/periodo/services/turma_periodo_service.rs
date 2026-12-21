use chrono::Utc;
use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::{
        periodo::{
            models::turma_periodo::TurmaPeriodo,
            repositories::turma_periodo_repository,
            services::periodo_service,
        },
        turma::services::turma_service,
    },
    infra::{authentication::auth_user::AuthenticatedUser, error::app_error::AppError},
};

pub fn add_turma_in_periodo(
    conn: &mut DbConn,
    turma_id: Uuid,
    periodo_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<(), AppError> {
    auth_user.require_dono()?;

    let turma = turma_service::validate_and_get_turma(conn, turma_id, auth_user)?;
    let periodo = periodo_service::validate_and_get_periodo(conn, periodo_id, auth_user)?;

    let now = Utc::now();
    let relation = TurmaPeriodo {
        turma_id: turma.id,
        periodo_id: periodo.id,
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    turma_periodo_repository::save(conn, &relation)?;
    Ok(())
}
