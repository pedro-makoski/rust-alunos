use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};
use uuid::Uuid;

use crate::{
    db::{DbPool, get_dbconn},
    domain::{
        professor::{models::professor::Professor, repositories::professor_repository},
        user::{models::user::User, repositories::user_repository},
    },
    infra::{
        authentication::{cookie::extract_jwt_cookie, jwt::verify_token},
        error::app_error::AppError,
    },
};

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user: User,
    pub professor: Option<Professor>,
}

impl AuthenticatedUser {
    pub fn is_teacher(&self) -> bool {
        self.professor.is_some()
    }

    pub fn professor_id(&self) -> Option<Uuid> {
        self.professor.as_ref().map(|p| p.id)
    }

    pub fn require_dono(&self) -> Result<(), AppError> {
        if self.is_teacher() {
            return Err(AppError::new_forbidden("Você não tem permissão para isso"));
        }
        Ok(())
    }

    pub fn effective_owner_id(&self) -> Uuid {
        match &self.professor {
            Some(prof) => prof.dono,
            None => self.user.id,
        }
    }
}

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    DbPool: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let token = extract_jwt_cookie(&parts.headers)
            .ok_or_else(|| AppError::new_unauthorized("Usuário não logado"))?;

        let user_id = verify_token(&token)?;

        let pool = DbPool::from_ref(state);
        let mut conn = get_dbconn(pool)?;

        let user = user_repository::find_by_id(&mut conn, user_id)?
            .ok_or_else(|| AppError::new_unauthorized("Usuário não logado"))?;

        let professor = professor_repository::find_by_user_related(&mut conn, user.id)?;

        Ok(AuthenticatedUser { user, professor })
    }
}
