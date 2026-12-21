use uuid::Uuid;

use crate::{
    db::DbConn,
    domain::{
        aluno::{
            models::nota_aluno::{GridNotaUserItem, GridNotas},
            repositories::{aluno_repository, nota_aluno_repository},
        },
        materia::services::materia_service,
        periodo::{
            models::periodo::PeriodoSample,
            repositories::periodo_repository,
            services::periodo_service,
        },
    },
    infra::{
        authentication::auth_user::AuthenticatedUser,
        error::app_error::AppError,
        utils::page::{PAGE_SIZE, Page},
    },
};

pub fn get_notas_of_materia(
    conn: &mut DbConn,
    materia_id: Uuid,
    periodo_id: Uuid,
    auth_user: &AuthenticatedUser,
) -> Result<GridNotas, AppError> {
    let owner_id = auth_user.effective_owner_id();
    let periodo = periodo_service::validate_and_get_periodo_by_owner(conn, periodo_id, owner_id)?;
    let materia = materia_service::validate_and_get_materia(conn, materia_id, auth_user)?;

    let notas =
        nota_aluno_repository::find_by_materia_id_and_periodo_id(conn, materia.id, periodo.id)?;

    let mut items = Vec::with_capacity(notas.len());
    for nota in notas {
        let aluno = aluno_repository::find_by_id(conn, nota.aluno_id)?
            .ok_or_else(AppError::new_not_found_error)?;

        items.push(GridNotaUserItem {
            id: aluno.id,
            nome: aluno.nome,
            nota: nota.nota,
            details_nota: nota.parse_details(),
        });
    }

    Ok(GridNotas {
        user_item_list: items,
    })
}

pub fn get_periodos_of_materia(
    conn: &mut DbConn,
    id_materia: Uuid,
    page_number: i64,
    auth_user: &AuthenticatedUser,
) -> Result<Page<PeriodoSample>, AppError> {
    let materia = materia_service::validate_and_get_materia(conn, id_materia, auth_user)?;
    let (items, total) =
        periodo_repository::find_by_materia_id(conn, materia.id, page_number, PAGE_SIZE)?;

    let content = items.into_iter().map(PeriodoSample::from).collect();
    Ok(Page::new(content, total, page_number, PAGE_SIZE))
}
