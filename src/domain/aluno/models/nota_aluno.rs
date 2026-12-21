use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::{
        aluno::models::aluno::Aluno,
        materia::models::materia::Materia,
        periodo::models::periodo::Periodo,
    },
    schema::nota_aluno_periodo_materia,
};

#[derive(
    Queryable, Selectable, Insertable, Identifiable, Associations, AsChangeset, Debug, Clone,
)]
#[diesel(primary_key(aluno_id, periodo_id, materia_id))]
#[diesel(belongs_to(Aluno, foreign_key = aluno_id))]
#[diesel(belongs_to(Periodo, foreign_key = periodo_id))]
#[diesel(belongs_to(Materia, foreign_key = materia_id))]
#[diesel(table_name = nota_aluno_periodo_materia)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NotaAluno {
    pub nota: Option<f64>,
    pub aluno_id: Uuid,
    pub periodo_id: Uuid,
    pub materia_id: Uuid,
    pub details: Option<Value>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DetailsNota {
    pub description: Option<String>,

    #[validate(range(
        min = 0.0,
        max = 100.0,
        message = "A nota deve estar entre 0 e 100"
    ))]
    pub nota: f64,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct NotaAlunoPayload {
    #[validate(range(
        min = 0.0,
        max = 100.0,
        message = "A nota deve estar entre 0 e 100"
    ))]
    pub nota: f64,

    #[validate(nested)]
    #[serde(default)]
    pub details_nota: Vec<DetailsNota>,

    pub id_aluno: Uuid,
    pub id_periodo: Uuid,
    pub materia_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetNotaAlunoResponse {
    pub nota: Option<f64>,
    pub details_nota: Vec<DetailsNota>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GridNotas {
    pub user_item_list: Vec<GridNotaUserItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GridNotaUserItem {
    pub id: Uuid,
    pub nome: Option<String>,
    pub nota: Option<f64>,
    pub details_nota: Vec<DetailsNota>,
}

impl NotaAluno {
    pub fn parse_details(&self) -> Vec<DetailsNota> {
        self.details
            .as_ref()
            .and_then(|value| serde_json::from_value::<Vec<DetailsNota>>(value.clone()).ok())
            .unwrap_or_default()
    }
}
