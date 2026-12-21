use std::collections::HashMap;

use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::{
        aluno::{
            models::aluno::AlunoDetails,
            repositories::nota_aluno_repository,
            services::aluno_service,
        },
        materia::repositories::materia_repository,
        periodo::repositories::periodo_repository,
    },
    infra::{authentication::auth_user::AuthenticatedUser, error::app_error::AppError},
};

pub fn get_aluno_details(
    conn: &mut DbConn,
    id_aluno: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<AlunoDetails, AppError> {
    let aluno = aluno_service::validate_and_get_aluno(conn, id_aluno, auth_user)?;
    let notas = nota_aluno_repository::find_by_aluno_id(conn, aluno.id)?;

    if notas.is_empty() {
        return Err(AppError::new_not_found_error());
    }

    let sum: f64 = notas.iter().filter_map(|n| n.nota).sum();
    let count = notas.iter().filter(|n| n.nota.is_some()).count();
    let media = if count > 0 { sum / count as f64 } else { 0.0 };

    let mut notas_relation = HashMap::new();

    for nota in &notas {
        let materia = materia_repository::find_by_id(conn, nota.materia_id)?
            .ok_or_else(AppError::new_not_found_error)?;
        let periodo = periodo_repository::find_by_id(conn, nota.periodo_id)?
            .ok_or_else(AppError::new_not_found_error)?;

        let materia_nome = materia.nome.unwrap_or_default();
        let periodo_tipo = periodo.tipo.unwrap_or_default();
        let date_init = periodo
            .inicio
            .map(|d| d.format("%d/%m/%Y").to_string())
            .unwrap_or_default();
        let date_end = periodo
            .fim
            .map(|d| d.format("%d/%m/%Y").to_string())
            .unwrap_or_default();

        let key = format!(
            "{} - {} de {} a {} / {}",
            materia_nome, periodo_tipo, date_init, date_end, periodo.id
        );

        notas_relation.insert(key, nota.nota.unwrap_or(0.0));
    }

    Ok(AlunoDetails {
        id_aluno: aluno.id,
        nota_media: media,
        materia_and_periodo_notas: notas_relation,
        nome_aluno: aluno.nome,
    })
}
