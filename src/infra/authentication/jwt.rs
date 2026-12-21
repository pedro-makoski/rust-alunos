use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::infra::{error::app_error::AppError, utils::env::get_value};

const JWT_ISSUER: &str = "java-alunos";
const DEFAULT_JWT_SECRET: &str = "kfdg?32ab";

#[derive(Debug, Serialize, Deserialize)]
struct TokenClaims {
    sub: String,
    iss: String,
    exp: usize,
}

fn get_jwt_secret() -> String {
    get_value("JWT_SECRET".to_string()).unwrap_or_else(|| DEFAULT_JWT_SECRET.to_string())
}

pub fn generate_token(user_id: Uuid) -> Result<String, AppError> {
    let expiration = (Utc::now() + Duration::days(1)).timestamp() as usize;
    let claims = TokenClaims {
        sub: user_id.to_string(),
        iss: JWT_ISSUER.to_string(),
        exp: expiration,
    };

    let secret = get_jwt_secret();
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::new_internal_server_error(None))
}

pub fn verify_token(token: &str) -> Result<Uuid, AppError> {
    let secret = get_jwt_secret();
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[JWT_ISSUER]);

    let token_data = decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::new_forbidden("Você não tem permissão para isso"))?;

    Uuid::parse_str(&token_data.claims.sub)
        .map_err(|_| AppError::new_forbidden("Você não tem permissão para isso"))
}
