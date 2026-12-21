use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::{turma::models::turma::Turma, user::models::user::User},
    infra::utils::validators::validate_past_or_present,
    schema::aluno,
};

#[derive(
    Queryable, Selectable, Insertable, Identifiable, Associations, AsChangeset, Debug, Clone,
)]
#[diesel(belongs_to(Turma, foreign_key = id_turma))]
#[diesel(belongs_to(User, foreign_key = dono))]
#[diesel(table_name = aluno)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Aluno {
    pub id: Uuid,
    pub nome: Option<String>,
    pub data_nascimento: Option<NaiveDate>,
    pub nome_pai: Option<String>,
    pub nome_mae: Option<String>,
    pub id_turma: Option<Uuid>,
    pub dono: Option<Uuid>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AlunoPayload {
    pub id_turma: Option<Uuid>,

    #[validate(length(
        min = 2,
        max = 250,
        message = "O nome deve ter entre 2 e 250 caracteres"
    ))]
    pub nome: String,

    #[validate(custom(function = "validate_past_or_present"))]
    pub data_nascimento: NaiveDate,

    #[validate(length(
        min = 2,
        max = 250,
        message = "O nome do pai deve ter entre 2 e 250 caracteres"
    ))]
    pub nome_pai: String,

    #[validate(length(
        min = 2,
        max = 250,
        message = "O nome da mãe deve ter entre 2 e 250 caracteres"
    ))]
    pub nome_mae: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreateAlunoResponse {
    pub id_aluno: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AlunoSample {
    pub id_aluno: Uuid,
    pub nome: Option<String>,
    pub nome_pai: Option<String>,
    pub nome_mae: Option<String>,
    pub data_nascimento: Option<NaiveDate>,
}

impl From<Aluno> for AlunoSample {
    fn from(value: Aluno) -> Self {
        Self {
            id_aluno: value.id,
            nome: value.nome,
            nome_pai: value.nome_pai,
            nome_mae: value.nome_mae,
            data_nascimento: value.data_nascimento,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AlunoDetails {
    pub id_aluno: Uuid,
    pub nota_media: f64,
    pub materia_and_periodo_notas: HashMap<String, f64>,
    pub nome_aluno: Option<String>,
}
