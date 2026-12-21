use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::DbConn,
    domain::user::{
        models::user::{LoginPayload, LoginResponse, MeResponse, User, UserPayload},
        repositories::user_repository,
    },
    infra::{
        authentication::{
            auth_user::AuthenticatedUser,
            cookie::{build_auth_cookie, build_logout_cookie},
            jwt::generate_token,
            password::{hash_password, verify_password},
        },
        error::app_error::AppError,
    },
};

pub fn do_login(
    conn: &mut DbConn,
    payload: LoginPayload,
) -> Result<(String, LoginResponse), AppError> {
    let user = user_repository::find_by_email(conn, &payload.email)?
        .ok_or_else(|| AppError::new_bad_request("Usuário ou senha incorretos"))?;

    if !verify_password(&payload.senha, &user.senha) {
        return Err(AppError::new_bad_request("Usuário ou senha incorretos"));
    }

    authenticate_user(&user)
}

pub fn create_account(
    conn: &mut DbConn,
    payload: UserPayload,
) -> Result<(String, LoginResponse), AppError> {
    let user = create_user(conn, payload)?;
    authenticate_user(&user)
}

pub fn create_user(conn: &mut DbConn, payload: UserPayload) -> Result<User, AppError> {
    payload
        .validate()
        .map_err(AppError::from_validation_error)?;

    if user_repository::find_by_email(conn, &payload.email)?.is_some() {
        return Err(AppError::new_bad_request("Email já cadastrado"));
    }

    let now = Utc::now();
    let hashed_password = hash_password(&payload.senha)?;

    let new_user = User {
        id: Uuid::new_v4(),
        email: payload.email,
        senha: hashed_password,
        data_nascimento: Some(payload.data_nascimento),
        nome: Some(payload.nome),
        sobrenome: Some(payload.sobrenome),
        created_at: Some(now),
        updated_at: Some(now),
        is_deleted: Some(false),
        deleted_at: None,
    };

    user_repository::create(conn, &new_user)
}

pub fn deslogin() -> (String, LoginResponse) {
    let cookie = build_logout_cookie();
    let response = LoginResponse {
        status_msg: "Usuário deslogado com sucesso!".to_string(),
        id_user: None,
    };

    (cookie, response)
}

pub fn me(auth_user: &AuthenticatedUser) -> MeResponse {
    MeResponse {
        nome: auth_user.user.nome.clone(),
        sobrenome: auth_user.user.sobrenome.clone(),
        is_teacher: auth_user.is_teacher(),
    }
}

fn authenticate_user(user: &User) -> Result<(String, LoginResponse), AppError> {
    let token = generate_token(user.id)?;
    let cookie = build_auth_cookie(&token);
    let response = LoginResponse {
        status_msg: "Usuário logado".to_string(),
        id_user: Some(user.id),
    };

    Ok((cookie, response))
}
