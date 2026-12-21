use bcrypt::{DEFAULT_COST, hash, verify};

use crate::infra::error::app_error::AppError;

pub fn hash_password(raw_password: &str) -> Result<String, AppError> {
    hash(raw_password, DEFAULT_COST).map_err(|_| AppError::new_internal_server_error(None))
}

pub fn verify_password(raw_password: &str, hashed_password: &str) -> bool {
    verify(raw_password, hashed_password).unwrap_or(false)
}
