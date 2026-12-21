mod common;

use axum::http::{Method, StatusCode};
use chrono::Local;
use serde_json::json;

use common::TestContext;
use rust_alunos::{
    domain::professor::models::professor::{CreateProfessorResponse, SampleProfessor},
    infra::utils::page::Page,
};

#[tokio::test]
async fn create_invalid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let today = Local::now().date_naive();
    let past = TestContext::past_date_years(20);

    let invalids = vec![
        json!({ "email": "emailwrong", "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "sen", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": today }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": today }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(
                Method::POST,
                "/professor/create",
                Some(&cookie),
                Some(payload),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn create_invalid_2() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let today = Local::now().date_naive();
    let past = TestContext::past_date_years(20);

    let invalids = vec![
        json!({ "email": null, "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": null, "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": null, "sobrenome": "Batata", "dataNascimento": today }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": null, "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": null }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(
                Method::POST,
                "/professor/create",
                Some(&cookie),
                Some(payload),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn create_valid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;

    let payload = json!({
        "email": TestContext::random_email(),
        "senha": "senhaaaaa",
        "nome": "Azul",
        "sobrenome": "Batata",
        "dataNascimento": TestContext::past_date_years(20)
    });

    let (status, _, _) = ctx
        .request(
            Method::POST,
            "/professor/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn get_my_professores() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let past = TestContext::past_date_years(20);

    let payloads = vec![
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": null, "senha": "senhaaaaa", "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
        json!({ "email": TestContext::random_email(), "senha": null, "nome": "Azul", "sobrenome": "Batata", "dataNascimento": past }),
    ];

    for payload in payloads {
        ctx.request(
            Method::POST,
            "/professor/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    }

    let (status, body) = ctx.get("/professor", Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<SampleProfessor> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 4);
}

#[tokio::test]
async fn get_professor_valid_by_id() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let email = TestContext::random_email();

    let payload = json!({
        "email": email,
        "senha": "senhaaaaa",
        "nome": "Azul",
        "sobrenome": "Batata",
        "dataNascimento": TestContext::past_date_years(20)
    });

    let (status, _, body) = ctx
        .request(
            Method::POST,
            "/professor/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let created: CreateProfessorResponse = TestContext::parse_json(&body);

    let (get_status, get_body) = ctx
        .get(&format!("/professor/{}", created.professor_id), Some(&cookie))
        .await;
    assert_eq!(get_status, StatusCode::OK);
    let sample: SampleProfessor = TestContext::parse_json(&get_body);

    assert_eq!(sample.nome.as_deref(), Some("Azul"));
    assert_eq!(sample.email, email);
    assert_eq!(sample.sobrenome.as_deref(), Some("Batata"));
}
