mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Local};
use serde_json::json;
use uuid::Uuid;

use common::TestContext;
use rust_alunos::{
    db::get_dbconn,
    domain::aluno::{
        models::{
            aluno::{AlunoDetails, AlunoSample, CreateAlunoResponse},
            nota_aluno::{DetailsNota, GetNotaAlunoResponse, NotaAlunoPayload},
        },
        repositories::aluno_repository,
    },
    infra::utils::page::Page,
};

#[tokio::test]
async fn create_invalid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;

    let past = TestContext::past_date_years(20);
    let future = Local::now().date_naive() + Duration::days(30 * 365);

    let invalids = vec![
        json!({ "idTurma": turma.id_turma, "nome": "", "dataNascimento": past, "nomePai": "PAI", "nomeMae": "MÃE" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": future, "nomePai": "PAI", "nomeMae": "MÃE" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "", "nomeMae": "" }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(Method::POST, "/aluno/create", Some(&cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn create_invalid_2() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let past = TestContext::past_date_years(20);

    let invalids = vec![
        json!({ "idTurma": null, "nome": "aaaaaa", "dataNascimento": past, "nomePai": "PAI", "nomeMae": "MÃE" }),
        json!({ "idTurma": turma.id_turma, "nome": null, "dataNascimento": past, "nomePai": "PAI", "nomeMae": "MÃE" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": null, "nomePai": "aaa", "nomeMae": "bbb" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": null, "nomeMae": "aaa" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "bbb", "nomeMae": null }),
    ];

    for payload in invalids {
        let (status, _, _) = ctx
            .request(Method::POST, "/aluno/create", Some(&cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn create_valid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;

    let payload = json!({
        "idTurma": turma.id_turma,
        "nome": "aaaaa",
        "dataNascimento": TestContext::past_date_years(30),
        "nomePai": "bbb",
        "nomeMae": "ccc"
    });

    let (status, _, _) = ctx
        .request(Method::POST, "/aluno/create", Some(&cookie), Some(payload))
        .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn get_my_alunos() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let past = TestContext::past_date_years(30);
    let future = Local::now().date_naive() + Duration::days(30 * 365);

    let payloads = vec![
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "bbb", "nomeMae": "ccc" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "bbb", "nomeMae": "ccc" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "bbb", "nomeMae": "ccc" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "bbb", "nomeMae": "ccc" }),
        json!({ "idTurma": turma.id_turma, "nome": "", "dataNascimento": past, "nomePai": "PAI", "nomeMae": "MÃE" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": future, "nomePai": "PAI", "nomeMae": "MÃE" }),
        json!({ "idTurma": turma.id_turma, "nome": "aaaaa", "dataNascimento": past, "nomePai": "", "nomeMae": "" }),
    ];

    for payload in payloads {
        ctx.request(Method::POST, "/aluno/create", Some(&cookie), Some(payload))
            .await;
    }

    let (status, body) = ctx.get("/aluno", Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<AlunoSample> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 4);
}

#[tokio::test]
async fn get_my_alunos_by_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let turma_with_teacher = ctx.create_random_turma(&dono_cookie).await;
    let turma_without_teacher = ctx.create_random_turma(&dono_cookie).await;

    for _ in 0..5 {
        ctx.create_random_aluno(&dono_cookie, turma_with_teacher.id_turma)
            .await;
    }
    for _ in 0..2 {
        ctx.create_random_aluno(&dono_cookie, turma_without_teacher.id_turma)
            .await;
    }

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    ctx.create_random_materia(
        &dono_cookie,
        turma_with_teacher.id_turma,
        professor.professor_id,
    )
    .await;

    let (status, body) = ctx.get("/aluno", Some(&teacher_cookie)).await;
    assert_eq!(status, StatusCode::OK);
    let page: Page<AlunoSample> = TestContext::parse_json(&body);
    assert_eq!(page.total_elements, 5);
}

#[tokio::test]
async fn get_aluno_valid_by_id() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&cookie).await;
    let birth = TestContext::past_date_years(30);

    let payload = json!({
        "idTurma": turma.id_turma,
        "nome": "aaaaa",
        "dataNascimento": birth,
        "nomePai": "bbb",
        "nomeMae": "ccc"
    });

    let (_, _, body) = ctx
        .request(Method::POST, "/aluno/create", Some(&cookie), Some(payload))
        .await;
    let created: CreateAlunoResponse = TestContext::parse_json(&body);

    let (status, get_body) = ctx
        .get(&format!("/aluno/{}", created.id_aluno), Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    let sample: AlunoSample = TestContext::parse_json(&get_body);

    assert_eq!(sample.nome.as_deref(), Some("aaaaa"));
    assert_eq!(sample.nome_mae.as_deref(), Some("ccc"));
    assert_eq!(sample.nome_pai.as_deref(), Some("bbb"));
    assert_eq!(sample.data_nascimento, Some(birth));
}

#[tokio::test]
async fn get_aluno_valid_by_id_on_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    let birth = TestContext::past_date_years(30);

    let payload = json!({
        "idTurma": turma.id_turma,
        "nome": "aaaaa",
        "dataNascimento": birth,
        "nomePai": "bbb",
        "nomeMae": "ccc"
    });

    let (_, _, body) = ctx
        .request(
            Method::POST,
            "/aluno/create",
            Some(&dono_cookie),
            Some(payload),
        )
        .await;
    let created: CreateAlunoResponse = TestContext::parse_json(&body);

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    ctx.create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;

    let (status, get_body) = ctx
        .get(
            &format!("/aluno/{}", created.id_aluno),
            Some(&teacher_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let sample: AlunoSample = TestContext::parse_json(&get_body);

    assert_eq!(sample.nome.as_deref(), Some("aaaaa"));
    assert_eq!(sample.nome_mae.as_deref(), Some("ccc"));
    assert_eq!(sample.nome_pai.as_deref(), Some("bbb"));
    assert_eq!(sample.data_nascimento, Some(birth));
}

#[tokio::test]
async fn get_aluno_valid_by_id_on_not_teacher() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    let aluno = ctx.create_random_aluno(&dono_cookie, turma.id_turma).await;
    let (_, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;

    let (status, _) = ctx
        .get(
            &format!("/aluno/{}", aluno.id_aluno),
            Some(&teacher_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn update_aluno_turma() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma1 = ctx.create_random_turma(&cookie).await;
    let turma2 = ctx.create_random_turma(&cookie).await;
    let aluno = ctx.create_random_aluno(&cookie, turma1.id_turma).await;

    let (status, _) = ctx
        .patch(
            &format!(
                "/aluno/turma/change?alunoId={}&turmaId={}",
                aluno.id_aluno, turma2.id_turma
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut conn = get_dbconn(ctx.pool.clone()).unwrap();
    let updated = aluno_repository::find_by_id(&mut conn, aluno.id_aluno)
        .unwrap()
        .unwrap();
    assert_eq!(updated.id_turma, Some(turma2.id_turma));
    assert_ne!(updated.id_turma, Some(turma1.id_turma));
}

#[tokio::test]
async fn update_aluno_turma_invalid() {
    let ctx = TestContext::new();
    let (_, cookie) = ctx.create_dono_user().await;
    let turma1 = ctx.create_random_turma(&cookie).await;
    let aluno = ctx.create_random_aluno(&cookie, turma1.id_turma).await;

    let (status, _) = ctx
        .patch(
            &format!(
                "/aluno/turma/change?alunoId={}&turmaId={}",
                aluno.id_aluno,
                Uuid::new_v4()
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let mut conn = get_dbconn(ctx.pool.clone()).unwrap();
    let unchanged = aluno_repository::find_by_id(&mut conn, aluno.id_aluno)
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.id_turma, Some(turma1.id_turma));
}

#[tokio::test]
async fn get_aluno_details_and_nota() {
    let ctx = TestContext::new();
    let (_, dono_cookie) = ctx.create_dono_user().await;

    let (professor, teacher_cookie) = ctx.create_random_professor(&dono_cookie).await;
    let turma = ctx.create_random_turma(&dono_cookie).await;
    let aluno = ctx.create_random_aluno(&dono_cookie, turma.id_turma).await;
    let materia = ctx
        .create_random_materia(&dono_cookie, turma.id_turma, professor.professor_id)
        .await;
    let periodo1 = ctx.create_random_periodo(&dono_cookie).await;
    let periodo2 = ctx.create_random_periodo(&dono_cookie).await;

    let nota_valid_1 = 50.2;
    let nota_valid_2 = 40.3;
    let nota_media = (nota_valid_1 + nota_valid_2) / 2.0;

    let s1 = ctx
        .create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: nota_valid_1,
                details_nota: vec![DetailsNota {
                    description: Some(TestContext::random_name()),
                    nota: 50.2,
                }],
                id_aluno: aluno.id_aluno,
                id_periodo: periodo1.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await;

    let s2 = ctx
        .create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: nota_valid_2,
                details_nota: vec![DetailsNota {
                    description: Some(TestContext::random_name()),
                    nota: 50.2,
                }],
                id_aluno: aluno.id_aluno,
                id_periodo: periodo2.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await;

    let s_invalid_1 = ctx
        .create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: -50.0,
                details_nota: vec![DetailsNota {
                    description: Some(TestContext::random_name()),
                    nota: 50.2,
                }],
                id_aluno: aluno.id_aluno,
                id_periodo: periodo1.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await;

    let s_invalid_2 = ctx
        .create_nota(
            &teacher_cookie,
            &NotaAlunoPayload {
                nota: 100.5,
                details_nota: vec![DetailsNota {
                    description: Some(TestContext::random_name()),
                    nota: 50.2,
                }],
                id_aluno: aluno.id_aluno,
                id_periodo: periodo1.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await;

    let (_, professor2_cookie) = ctx.create_random_professor(&dono_cookie).await;

    let s_forbidden = ctx
        .create_nota(
            &professor2_cookie,
            &NotaAlunoPayload {
                nota: 50.2,
                details_nota: vec![DetailsNota {
                    description: Some(TestContext::random_name()),
                    nota: 50.2,
                }],
                id_aluno: aluno.id_aluno,
                id_periodo: periodo1.id_periodo,
                materia_id: materia.materia_id,
            },
        )
        .await;

    let details_uri = format!(
        "/aluno/nota-aluno/details?idAluno={}&idMateria={}&idPeriodo={}",
        aluno.id_aluno, materia.materia_id, periodo1.id_periodo
    );
    let overview_uri = format!("/aluno/overview/{}", aluno.id_aluno);

    let (get_forbidden_status, _) = ctx.get(&details_uri, Some(&professor2_cookie)).await;
    let (overview_forbidden_status, _) = ctx.get(&overview_uri, Some(&professor2_cookie)).await;

    let (get_status, get_body) = ctx.get(&details_uri, Some(&teacher_cookie)).await;
    let nota_body: GetNotaAlunoResponse = TestContext::parse_json(&get_body);

    let (overview_status, overview_body) = ctx.get(&overview_uri, Some(&teacher_cookie)).await;
    let overview: AlunoDetails = TestContext::parse_json(&overview_body);

    assert_eq!(s1, StatusCode::NO_CONTENT);
    assert_eq!(s2, StatusCode::NO_CONTENT);
    assert_eq!(s_invalid_1, StatusCode::BAD_REQUEST);
    assert_eq!(s_invalid_2, StatusCode::BAD_REQUEST);
    assert_eq!(s_forbidden, StatusCode::NOT_FOUND);
    assert_eq!(get_forbidden_status, StatusCode::NOT_FOUND);
    assert_eq!(overview_forbidden_status, StatusCode::NOT_FOUND);
    assert_eq!(get_status, StatusCode::OK);
    assert_eq!(overview_status, StatusCode::OK);

    assert_eq!(nota_body.nota, Some(nota_valid_1));
    assert_eq!(overview.nota_media, nota_media);
    assert_eq!(overview.id_aluno, aluno.id_aluno);
}
