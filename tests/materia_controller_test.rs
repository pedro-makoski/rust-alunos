mod common;

use axum::http::{Method, StatusCode};
use serde_json::json;

use common::TestContext;
use rust_alunos::{
    db::get_dbconn,
    domain::{
        aluno::models::nota_aluno::{GridNotas, NotaAlunoPayload},
        materia::{
            models::materia::{CreateMateriaResponse, MateriaSample},
            repositories::materia_repository,
        },
        periodo::models::periodo::PeriodoSample,
    },
    infra::utils::page::Page,
};

#[tokio::test]
async fn create_invalid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;
    let turma = ctx.create_random_turma(&cookie).await;

    let payload = json!({
        "nome": "a",
        "professorId": professor.professor_id,
        "turmaId": turma.id_turma
    });

    let (status, _, _) = ctx
        .request(
            Method::POST,
            "/materia/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn create_invalid_2() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;
    let turma = ctx.create_random_turma(&cookie).await;

    let payload = json!({
        "nome": null,
        "professorId": professor.professor_id,
        "turmaId": turma.id_turma
    });

    let (status, _, _) = ctx
        .request(
            Method::POST,
            "/materia/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn create_valid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;

    let payload = json!({
        "nome": TestContext::random_name(),
        "professorId": professor.professor_id,
        "turmaId": turma.id_turma
    });

    let (status, _, _) = ctx
        .request(
            Method::POST,
            "/materia/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn get_my_materias() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;

    let payloads = vec![
        json!({ "nome": "fjdjfklsdjf", "professorId": professor.professor_id, "turmaId": turma.id_turma }),
        json!({ "nome": "vkflkgflkdglfkgkdflç", "professorId": professor.professor_id, "turmaId": turma.id_turma }),
        json!({ "nome": "kdlkgldkglfgkfdlçgfd", "professorId": professor.professor_id, "turmaId": turma.id_turma }),
        json!({ "nome": null, "professorId": professor.professor_id, "turmaId": turma.id_turma }),
        json!({ "nome": "a", "professorId": professor.professor_id, "turmaId": turma.id_turma }),
    ];

    for payload in payloads {
        ctx.request(
            Method::POST,
            "/materia/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    }

    let (status, body) = ctx.get("/materia", Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<MateriaSample> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 3);
}

#[tokio::test]
async fn get_materia_valid_by_id() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;
    let nome = TestContext::random_name();

    let payload = json!({
        "nome": nome,
        "professorId": professor.professor_id,
        "turmaId": turma.id_turma
    });

    let (_, _, body) = ctx
        .request(
            Method::POST,
            "/materia/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    let created: CreateMateriaResponse = TestContext::parse_json(&body);

    let (status, get_body) = ctx
        .get(&format!("/materia/{}", created.materia_id), Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    let sample: MateriaSample = TestContext::parse_json(&get_body);
    assert_eq!(sample.nome.as_deref(), Some(nome.as_str()));
}

#[tokio::test]
async fn get_materia_valid_by_id_on_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    let nome = TestContext::random_name();

    let payload = json!({
        "nome": nome,
        "professorId": professor.professor_id,
        "turmaId": turma.id_turma
    });

    let (_, _, body) = ctx
        .request(
            Method::POST,
            "/materia/create",
            Some(&dono_cookie),
            Some(payload),
        )
        .await;
    let created: CreateMateriaResponse = TestContext::parse_json(&body);

    let (status, get_body) = ctx
        .get(
            &format!("/materia/{}", created.materia_id),
            Some(&teacher_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let sample: MateriaSample = TestContext::parse_json(&get_body);
    assert_eq!(sample.nome.as_deref(), Some(nome.as_str()));
}

#[tokio::test]
async fn get_materia_valid_by_id_on_not_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    let (professor, _) = ctx.create_random_professor(&dono_cookie).await;
    let (_, professor2_cookie) = ctx.create_random_professor(&dono_cookie).await;

    let materia = ctx
        .create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;

    let (status, _) = ctx
        .get(
            &format!("/materia/{}", materia.materia_id),
            Some(&professor2_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn change_turma_in_materia() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma1 = ctx.create_random_turma(&cookie).await;
    let turma2 = ctx.create_random_turma(&cookie).await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;
    let materia = ctx
        .create_random_materia(&cookie, turma1.id_turma, professor.professor_id)
        .await;

    let (status, _) = ctx
        .patch(
            &format!(
                "/materia/change-turma-materia/{}?turmaId={}",
                materia.materia_id, turma2.id_turma
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut conn = get_dbconn(ctx.pool.clone()).unwrap();
    let updated = materia_repository::find_by_id(&mut conn, materia.materia_id)
        .unwrap()
        .unwrap();
    assert_eq!(updated.turma, Some(turma2.id_turma));
}

#[tokio::test]
async fn get_notas_of_materia() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    let materia = ctx
        .create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;
    let periodo = ctx.create_random_periodo(&dono_cookie).await;
    let (_, enemy_cookie) = ctx.create_random_professor(&dono_cookie).await;

    let aluno1 = ctx.create_random_aluno(&dono_cookie, turma.id_turma).await;
    let aluno2 = ctx.create_random_aluno(&dono_cookie, turma.id_turma).await;
    let aluno3 = ctx.create_random_aluno(&dono_cookie, turma.id_turma).await;

    let nota1 = 35.0;
    let nota2 = 70.0;
    let nota3 = 40.0;

    assert_eq!(
        ctx.create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: nota1,
                details_nota: vec![],
                id_aluno: aluno1.id_aluno,
                id_periodo: periodo.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await,
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        ctx.create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: nota2,
                details_nota: vec![],
                id_aluno: aluno2.id_aluno,
                id_periodo: periodo.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await,
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        ctx.create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: nota3,
                details_nota: vec![],
                id_aluno: aluno3.id_aluno,
                id_periodo: periodo.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await,
        StatusCode::NO_CONTENT
    );

    let wrong_status = ctx
        .create_nota(
            &enemy_cookie,
            &NotaAlunoPayload {
                nota: 51.0,
                details_nota: vec![],
                id_aluno: aluno2.id_aluno,
                id_periodo: periodo.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await;
    assert_eq!(wrong_status, StatusCode::NOT_FOUND);

    let grid_uri = format!(
        "/materia/grid-materias/get?periodoId={}&materiaId={}",
        periodo.id_periodo, materia.materia_id
    );

    let (status, body) = ctx.get(&grid_uri, Some(&teacher_cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let grid: GridNotas = TestContext::parse_json(&body);

    let (forbidden_status, _) = ctx.get(&grid_uri, Some(&enemy_cookie)).await;
    assert_eq!(forbidden_status, StatusCode::NOT_FOUND);

    assert_eq!(grid.user_item_list.len(), 3);
    for item in grid.user_item_list {
        if item.nome == aluno1.nome {
            assert_eq!(item.nota, Some(nota1));
        } else if item.nome == aluno2.nome {
            assert_eq!(item.nota, Some(nota2));
        } else if item.nome == aluno3.nome {
            assert_eq!(item.nota, Some(nota3));
        } else {
            panic!("Usuário inválido adicionado no meio");
        }
    }
}

#[tokio::test]
async fn get_periodos_of_materia() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;
    let materia = ctx
        .create_random_materia(&cookie, turma.id_turma, professor.professor_id)
        .await;

    let periodo1 = ctx.create_random_periodo(&cookie).await;
    let periodo2 = ctx.create_random_periodo(&cookie).await;
    let periodo3 = ctx.create_random_periodo(&cookie).await;
    let _periodo4 = ctx.create_random_periodo(&cookie).await;

    for periodo in [&periodo1, &periodo2, &periodo3] {
        let (status, _) = ctx
            .patch(
                &format!(
                    "/materia/add-periodo-in-materia/{}?periodoId={}",
                    materia.materia_id, periodo.id_periodo
                ),
                Some(&cookie),
            )
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let (status, body) = ctx
        .get(
            &format!("/materia/grid-materia/get-periodos?idMateria={}", materia.materia_id),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<PeriodoSample> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 3);

    let ids: Vec<_> = page.content.iter().map(|p| p.id_periodo).collect();
    assert!(ids.contains(&periodo1.id_periodo));
    assert!(ids.contains(&periodo2.id_periodo));
    assert!(ids.contains(&periodo3.id_periodo));
}

#[tokio::test]
async fn get_materias_of_aluno() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let turma1 = ctx.create_random_turma(&cookie).await;
    let turma2 = ctx.create_random_turma(&cookie).await;
    let (professor, _) = ctx.create_random_professor(&cookie).await;

    let aluno1 = ctx.create_random_aluno(&cookie, turma1.id_turma).await;
    let _aluno2 = ctx.create_random_aluno(&cookie, turma1.id_turma).await;
    let _aluno3 = ctx.create_random_aluno(&cookie, turma2.id_turma).await;

    let materia1 = ctx
        .create_random_materia(&cookie, turma1.id_turma, professor.professor_id)
        .await;
    let materia2 = ctx
        .create_random_materia(&cookie, turma1.id_turma, professor.professor_id)
        .await;
    let _materia3 = ctx
        .create_random_materia(&cookie, turma2.id_turma, professor.professor_id)
        .await;

    let (status, body) = ctx
        .get(
            &format!("/materia/materias-of-aluno/{}", aluno1.id_aluno),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<MateriaSample> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 2);

    let ids: Vec<_> = page.content.iter().map(|m| m.id_materia).collect();
    assert!(ids.contains(&materia1.materia_id));
    assert!(ids.contains(&materia2.materia_id));
}
