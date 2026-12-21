use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::{
    domain::{materia::models::materia::Materia, periodo::models::periodo::Periodo},
    schema::periodo_materia,
};

#[derive(Queryable, Selectable, Insertable, Identifiable, Associations, Debug, Clone)]
#[diesel(primary_key(materia_id, periodo_id))]
#[diesel(belongs_to(Materia, foreign_key = materia_id))]
#[diesel(belongs_to(Periodo, foreign_key = periodo_id))]
#[diesel(table_name = periodo_materia)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct PeriodoMateria {
    pub materia_id: Uuid,
    pub periodo_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}
