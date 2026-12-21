use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{domain::user::models::user::User, schema::turma};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum TipoTurma {
    SUPERIOR,
    MEDIO,
    FUNDAMENTAL,
    INFANTIL,
}

impl TipoTurma {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoTurma::SUPERIOR => "SUPERIOR",
            TipoTurma::MEDIO => "MEDIO",
            TipoTurma::FUNDAMENTAL => "FUNDAMENTAL",
            TipoTurma::INFANTIL => "INFANTIL",
        }
    }

    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "SUPERIOR" => Some(TipoTurma::SUPERIOR),
            "MEDIO" => Some(TipoTurma::MEDIO),
            "FUNDAMENTAL" => Some(TipoTurma::FUNDAMENTAL),
            "INFANTIL" => Some(TipoTurma::INFANTIL),
            _ => None,
        }
    }
}

#[derive(
    Queryable, Selectable, Insertable, Identifiable, Associations, AsChangeset, Debug, Clone,
)]
#[diesel(belongs_to(User, foreign_key = dono))]
#[diesel(table_name = turma)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Turma {
    pub id: Uuid,
    pub nome: Option<String>,
    pub tipo: Option<String>,
    pub tamanho_maximo: Option<i64>,
    pub dono: Option<Uuid>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TurmaPayload {
    #[validate(length(
        min = 3,
        max = 250,
        message = "O nome deve entre 3 e 250 caracteres"
    ))]
    pub nome: String,

    pub tipo_turma: TipoTurma,

    #[validate(range(min = 0, message = "A sala não pode ter quantidade negativa"))]
    pub tamanho_maximo: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreateTurmaResponse {
    pub id_turma: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SampleTurma {
    pub id: Uuid,
    pub nome: Option<String>,
    pub tipo_turma: Option<TipoTurma>,
    pub tamanho_maximo_turma: Option<i64>,
}

impl From<Turma> for SampleTurma {
    fn from(value: Turma) -> Self {
        let tipo_turma = value.tipo.as_deref().and_then(TipoTurma::from_db_str);
        Self {
            id: value.id,
            nome: value.nome,
            tipo_turma,
            tamanho_maximo_turma: value.tamanho_maximo,
        }
    }
}
