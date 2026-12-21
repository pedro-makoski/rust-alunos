mod common;

use axum::http::{Method, StatusCode};
use serde_json::json;

use common::TestContext;
use rust_alunos::{
    domain::turma::models::turma::{CreateTurmaResponse, SampleTurma, TipoTurma},
    infra::utils::page::Page,
};

#[tokio::test]
async fn create_invalid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let invalids = vec![
        json!({ "nome": "a", "tipoTurma": "FUNDAMENTAL", "tamanhoMaximo": 20 }),
        json!({ "nome": "bccca", "tipoTurma": "FUNDAMENTAL", "tamanhoMaximo": -50 }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(Method::POST, "/turma/create", Some(&cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn create_invalid_2() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let invalids = vec![
        json!({ "nome": null, "tipoTurma": "FUNDAMENTAL", "tamanhoMaximo": 20 }),
        json!({ "nome": "bccca", "tipoTurma": null, "tamanhoMaximo": -50 }),
        json!({ "nome": "bccca", "tipoTurma": "MEDIO", "tamanhoMaximo": null }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(Method::POST, "/turma/create", Some(&cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn create_valid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let payload = json!({
        "nome": "bccca",
        "tipoTurma": "MEDIO",
        "tamanhoMaximo": 20
    });

    let (status, _, _) = ctx
        .request(Method::POST, "/turma/create", Some(&cookie), Some(payload))
        .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn get_my_turmas() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let payloads = vec![
        json!({ "nome": null, "tipoTurma": "FUNDAMENTAL", "tamanhoMaximo": 20 }),
        json!({ "nome": "bccca", "tipoTurma": null, "tamanhoMaximo": -50 }),
        json!({ "nome": "bccca", "tipoTurma": "MEDIO", "tamanhoMaximo": null }),
        json!({ "nome": "bccca", "tipoTurma": "MEDIO", "tamanhoMaximo": 20 }),
        json!({ "nome": "bccca", "tipoTurma": "MEDIO", "tamanhoMaximo": 20 }),
        json!({ "nome": "bccca", "tipoTurma": "MEDIO", "tamanhoMaximo": 20 }),
        json!({ "nome": "bccca", "tipoTurma": "MEDIO", "tamanhoMaximo": 20 }),
    ];

    for payload in payloads {
        ctx.request(Method::POST, "/turma/create", Some(&cookie), Some(payload))
            .await;
    }

    let (status, body) = ctx.get("/turma", Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<SampleTurma> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 4);
}

#[tokio::test]
async fn get_turma_valid_by_id() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let payload = json!({
        "nome": "bccca",
        "tipoTurma": "MEDIO",
        "tamanhoMaximo": 20
    });

    let (status, _, body) = ctx
        .request(Method::POST, "/turma/create", Some(&cookie), Some(payload))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let created: CreateTurmaResponse = TestContext::parse_json(&body);

    let (get_status, get_body) = ctx
        .get(&format!("/turma/{}", created.id_turma), Some(&cookie))
        .await;
    assert_eq!(get_status, StatusCode::OK);
    let sample: SampleTurma = TestContext::parse_json(&get_body);

    assert_eq!(sample.nome.as_deref(), Some("bccca"));
    assert_eq!(sample.tipo_turma, Some(TipoTurma::MEDIO));
    assert_eq!(sample.tamanho_maximo_turma, Some(20));
}

#[tokio::test]
async fn get_my_turma_by_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let turma1 = ctx.create_random_turma(&dono_cookie).await;
    let turma2 = ctx.create_random_turma(&dono_cookie).await;
    let _turma3 = ctx.create_random_turma(&dono_cookie).await;

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    let _professor2 = ctx.create_random_professor(&dono_cookie).await;

    ctx.create_random_materia(&dono_cookie, turma1.id_turma, professor.professor_id)
        .await;
    ctx.create_random_materia(&dono_cookie, turma2.id_turma, professor.professor_id)
        .await;

    let (status, body) = ctx.get("/turma", Some(&teacher_cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<SampleTurma> = TestContext::parse_json(&body);

    assert_eq!(page.total_elements, 2);
    let ids: Vec<_> = page.content.iter().map(|t| t.id).collect();
    assert!(ids.contains(&turma1.id_turma));
    assert!(ids.contains(&turma2.id_turma));
}

#[tokio::test]
async fn get_turma_valid_by_id_on_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let payload = json!({
        "nome": "bccca",
        "tipoTurma": "MEDIO",
        "tamanhoMaximo": 20
    });
    let (_, _, body) = ctx
        .request(
            Method::POST,
            "/turma/create",
            Some(&dono_cookie),
            Some(payload),
        )
        .await;
    let turma: CreateTurmaResponse = TestContext::parse_json(&body);

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    ctx.create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;

    let (status, get_body) = ctx
        .get(&format!("/turma/{}", turma.id_turma), Some(&teacher_cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    let sample: SampleTurma = TestContext::parse_json(&get_body);

    assert_eq!(sample.nome.as_deref(), Some("bccca"));
    assert_eq!(sample.tipo_turma, Some(TipoTurma::MEDIO));
    assert_eq!(sample.tamanho_maximo_turma, Some(20));
}

#[tokio::test]
async fn get_turma_valid_by_id_on_not_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let turma = ctx.create_random_turma(&dono_cookie).await;
    let (_, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;

    let (status, _) = ctx
        .get(&format!("/turma/{}", turma.id_turma), Some(&teacher_cookie))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
