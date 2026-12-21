mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Local};
use serde_json::json;

use common::TestContext;
use rust_alunos::{
    db::get_dbconn,
    domain::periodo::{
        models::periodo::{CreatePeriodoResponse, PeriodoSample, TipoPeriodo},
        repositories::turma_periodo_repository,
    },
    infra::utils::page::Page,
};

#[tokio::test]
async fn create_invalid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let date = TestContext::past_date_years(20);

    let invalids = vec![
        json!({ "tipoPeriodo": null, "inicio": date, "fim": date }),
        json!({ "tipoPeriodo": "ANUAL", "inicio": null, "fim": date }),
        json!({ "tipoPeriodo": "ANUAL", "inicio": date, "fim": null }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(
                Method::POST,
                "/periodo/create",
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
    let date = TestContext::past_date_years(20);

    let payload = json!({
        "tipoPeriodo": "ANUAL",
        "inicio": date,
        "fim": date
    });

    let (status, _, _) = ctx
        .request(
            Method::POST,
            "/periodo/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn get_my_periodos() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let date = TestContext::past_date_years(20);

    let payloads = vec![
        json!({ "tipoPeriodo": null, "inicio": date, "fim": date }),
        json!({ "tipoPeriodo": "ANUAL", "inicio": date, "fim": null }),
        json!({ "tipoPeriodo": "ANUAL", "inicio": date, "fim": date }),
        json!({ "tipoPeriodo": "ANUAL", "inicio": date, "fim": date }),
        json!({ "tipoPeriodo": "ANUAL", "inicio": date, "fim": date }),
    ];

    for payload in payloads {
        ctx.request(
            Method::POST,
            "/periodo/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    }

    let (status, body) = ctx.get("/periodo", Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<PeriodoSample> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 3);
}

#[tokio::test]
async fn get_periodo_valid_by_id() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let inicio = Local::now().date_naive() - Duration::days(60);
    let fim = Local::now().date_naive();

    let payload = json!({
        "tipoPeriodo": "BIMESTRAL",
        "inicio": inicio,
        "fim": fim
    });

    let (_, _, body) = ctx
        .request(
            Method::POST,
            "/periodo/create",
            Some(&cookie),
            Some(payload),
        )
        .await;
    let created: CreatePeriodoResponse = TestContext::parse_json(&body);

    let (get_status, get_body) = ctx
        .get(&format!("/periodo/{}", created.id_periodo), Some(&cookie))
        .await;
    assert_eq!(get_status, StatusCode::OK);
    let sample: PeriodoSample = TestContext::parse_json(&get_body);

    assert_eq!(sample.tipo_periodo, Some(TipoPeriodo::BIMESTRAL));
    assert_eq!(sample.inicio, Some(inicio));
    assert_eq!(sample.fim, Some(fim));
}

#[tokio::test]
async fn add_turma_in_periodo() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let periodo = ctx.create_random_periodo(&cookie).await;

    let (status, _) = ctx
        .patch(
            &format!(
                "/periodo/add-turma-in-periodo/{}?turmaId={}",
                periodo.id_periodo, turma.id_turma
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut conn = get_dbconn(ctx.pool.clone()).unwrap();
    let relation = turma_periodo_repository::find_by_ids(&mut conn, turma.id_turma, periodo.id_periodo)
        .unwrap();
    assert!(relation.is_some());
}

#[tokio::test]
async fn get_my_periodo_by_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let periodo1 = ctx.create_random_periodo(&dono_cookie).await;
    let periodo2 = ctx.create_random_periodo(&dono_cookie).await;
    let _periodo3 = ctx.create_random_periodo(&dono_cookie).await;

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    ctx.create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;

    for periodo in [&periodo1, &periodo2] {
        let (status, _) = ctx
            .patch(
                &format!(
                    "/periodo/add-turma-in-periodo/{}?turmaId={}",
                    periodo.id_periodo, turma.id_turma
                ),
                Some(&dono_cookie),
            )
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let (status, body) = ctx.get("/periodo", Some(&teacher_cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<PeriodoSample> = TestContext::parse_json(&body);

    assert_eq!(page.total_elements, 2);
    let ids: Vec<_> = page.content.iter().map(|p| p.id_periodo).collect();
    assert!(ids.contains(&periodo1.id_periodo));
    assert!(ids.contains(&periodo2.id_periodo));
}

#[tokio::test]
async fn get_periodo_valid_by_id_on_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let inicio = Local::now().date_naive() - Duration::days(90);
    let fim = Local::now().date_naive();
    let payload = json!({
        "tipoPeriodo": "ANUAL",
        "inicio": inicio,
        "fim": fim
    });

    let (_, _, body) = ctx
        .request(
            Method::POST,
            "/periodo/create",
            Some(&dono_cookie),
            Some(payload),
        )
        .await;
    let periodo: CreatePeriodoResponse = TestContext::parse_json(&body);

    let turma = ctx.create_random_turma(&dono_cookie).await;
    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    ctx.create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;

    ctx.patch(
        &format!(
            "/periodo/add-turma-in-periodo/{}?turmaId={}",
            periodo.id_periodo, turma.id_turma
        ),
        Some(&dono_cookie),
    )
    .await;

    let (status, get_body) = ctx
        .get(
            &format!("/periodo/{}", periodo.id_periodo),
            Some(&teacher_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let sample: PeriodoSample = TestContext::parse_json(&get_body);

    assert_eq!(sample.tipo_periodo, Some(TipoPeriodo::ANUAL));
    assert_eq!(sample.inicio, Some(inicio));
    assert_eq!(sample.fim, Some(fim));
}

#[tokio::test]
async fn get_periodo_valid_by_id_on_not_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let periodo = ctx.create_random_periodo(&dono_cookie).await;
    let (_, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;

    let (status, _) = ctx
        .get(
            &format!("/periodo/{}", periodo.id_periodo),
            Some(&teacher_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
