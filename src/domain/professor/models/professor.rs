use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::user::models::user::User,
    infra::utils::validators::validate_past,
    schema::professor,
};

#[derive(
    Queryable, Selectable, Insertable, Identifiable, Associations, AsChangeset, Debug, Clone,
)]
#[diesel(belongs_to(User, foreign_key = dono))]
#[diesel(table_name = professor)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Professor {
    pub id: Uuid,
    pub dono: Uuid,
    pub user_related: Option<Uuid>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfessorPayload {
    #[validate(email(message = "O email não parece ser um email"))]
    pub email: Option<String>,

    #[validate(length(min = 8, message = "A senha deve ter no mínimo 8 caracteres"))]
    pub senha: Option<String>,

    #[validate(length(
        min = 1,
        max = 250,
        message = "O nome não pode ser nulo"
    ))]
    pub nome: String,

    #[validate(length(
        min = 1,
        max = 250,
        message = "O sobrenome não pode ser nulo"
    ))]
    pub sobrenome: String,

    #[validate(custom(function = "validate_past"))]
    pub data_nascimento: NaiveDate,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreateProfessorResponse {
    pub professor_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SampleProfessor {
    pub id_professor: Uuid,
    pub nome: Option<String>,
    pub sobrenome: Option<String>,
    pub data_nascimento: Option<NaiveDate>,
    pub email: String,
}

impl SampleProfessor {
    pub fn from_parts(professor: &Professor, user: &User) -> Self {
        Self {
            id_professor: professor.id,
            nome: user.nome.clone(),
            sobrenome: user.sobrenome.clone(),
            data_nascimento: user.data_nascimento,
            email: user.email.clone(),
        }
    }
}
