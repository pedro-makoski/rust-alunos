use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    domain::{periodo::models::periodo::Periodo, turma::models::turma::Turma},
    schema::turma_periodo,
};

#[derive(Queryable, Selectable, Insertable, Identifiable, Associations, Debug, Clone)]
#[diesel(primary_key(turma_id, periodo_id))]
#[diesel(belongs_to(Turma, foreign_key = turma_id))]
#[diesel(belongs_to(Periodo, foreign_key = periodo_id))]
#[diesel(table_name = turma_periodo)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct TurmaPeriodo {
    pub turma_id: Uuid,
    pub periodo_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}
