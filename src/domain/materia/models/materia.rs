use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::{
        professor::models::professor::{Professor, SampleProfessor},
        turma::models::turma::{SampleTurma, Turma},
        user::models::user::User,
    },
    schema::materia,
};

#[derive(
    Queryable, Selectable, Insertable, Identifiable, Associations, AsChangeset, Debug, Clone,
)]
#[diesel(belongs_to(User, foreign_key = dono))]
#[diesel(belongs_to(Professor, foreign_key = professor))]
#[diesel(belongs_to(Turma, foreign_key = turma))]
#[diesel(table_name = materia)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Materia {
    pub id: Uuid,
    pub nome: Option<String>,
    pub professor: Option<Uuid>,
    pub turma: Option<Uuid>,
    pub dono: Option<Uuid>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub is_deleted: Option<bool>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Serialize, Validate, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MateriaPayload {
    #[validate(length(
        min = 2,
        max = 250,
        message = "O nome do usuário deve ter entre e 2 e 250 caracteres"
    ))]
    pub nome: String,

    pub professor_id: Uuid,
    pub turma_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreateMateriaResponse {
    pub materia_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MateriaSample {
    pub id_materia: Uuid,
    pub nome: Option<String>,
    pub sample_professor: SampleProfessor,
    pub sample_turma: SampleTurma,
}
