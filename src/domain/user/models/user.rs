use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    infra::utils::validators::validate_past_or_present,
    schema::users,
};

#[derive(Queryable, Selectable, Insertable, Identifiable, AsChangeset, Debug, Clone)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub senha: String,
    pub data_nascimento: Option<NaiveDate>,
    pub nome: Option<String>,
    pub sobrenome: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserPayload {
    #[validate(email(message = "O email não parece ser um email"))]
    pub email: String,

    #[validate(length(
        min = 8,
        max = 250,
        message = "A sua senha deve entre 8 e 250 caracteres"
    ))]
    pub senha: String,

    #[validate(custom(function = "validate_past_or_present"))]
    pub data_nascimento: NaiveDate,

    #[validate(length(
        min = 2,
        max = 250,
        message = "O seu nome deve ter entre 2 e 250 caracteres"
    ))]
    pub nome: String,

    #[validate(length(
        min = 2,
        max = 250,
        message = "O seu sobrenome deve ter entre 2 e 250 caracteres"
    ))]
    pub sobrenome: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LoginPayload {
    pub email: String,
    pub senha: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub status_msg: String,
    pub id_user: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MeResponse {
    pub nome: Option<String>,
    pub sobrenome: Option<String>,
    pub is_teacher: bool,
}
