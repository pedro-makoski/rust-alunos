use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{domain::user::models::user::User, schema::periodo};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum TipoPeriodo {
    SEMESTRAL,
    ANUAL,
    TRIMESTRAL,
    BIMESTRAL,
}

impl TipoPeriodo {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoPeriodo::SEMESTRAL => "SEMESTRAL",
            TipoPeriodo::ANUAL => "ANUAL",
            TipoPeriodo::TRIMESTRAL => "TRIMESTRAL",
            TipoPeriodo::BIMESTRAL => "BIMESTRAL",
        }
    }

    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "SEMESTRAL" => Some(TipoPeriodo::SEMESTRAL),
            "ANUAL" => Some(TipoPeriodo::ANUAL),
            "TRIMESTRAL" => Some(TipoPeriodo::TRIMESTRAL),
            "BIMESTRAL" => Some(TipoPeriodo::BIMESTRAL),
            _ => None,
        }
    }
}

#[derive(
    Queryable, Selectable, Insertable, Identifiable, Associations, AsChangeset, Debug, Clone,
)]
#[diesel(belongs_to(User, foreign_key = dono))]
#[diesel(table_name = periodo)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Periodo {
    pub id: Uuid,
    pub tipo: Option<String>,
    pub inicio: Option<NaiveDate>,
    pub fim: Option<NaiveDate>,
    pub dono: Option<Uuid>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PeriodoPayload {
    pub tipo_periodo: TipoPeriodo,
    pub inicio: NaiveDate,
    pub fim: NaiveDate,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreatePeriodoResponse {
    pub id_periodo: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PeriodoSample {
    pub id_periodo: Uuid,
    pub inicio: Option<NaiveDate>,
    pub fim: Option<NaiveDate>,
    pub tipo_periodo: Option<TipoPeriodo>,
}

impl From<Periodo> for PeriodoSample {
    fn from(value: Periodo) -> Self {
        let tipo_periodo = value.tipo.as_deref().and_then(TipoPeriodo::from_db_str);
        Self {
            id_periodo: value.id,
            inicio: value.inicio,
            fim: value.fim,
            tipo_periodo,
        }
    }
}
