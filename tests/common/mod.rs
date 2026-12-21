use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use chrono::{Duration, Local, NaiveDate};
use http_body_util::BodyExt;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

use rust_alunos::{
    build_app,
    db::{DbPool, create_db_pool},
    domain::{
        aluno::models::{
            aluno::{AlunoSample, CreateAlunoResponse},
            nota_aluno::NotaAlunoPayload,
        },
        materia::models::materia::CreateMateriaResponse,
        periodo::models::periodo::CreatePeriodoResponse,
        professor::models::professor::CreateProfessorResponse,
        turma::models::turma::CreateTurmaResponse,
        user::models::user::LoginResponse,
    },
    infra::utils::env::load_env,
};

#[allow(dead_code)]
pub struct TestContext {
    pub pool: DbPool,
    pub app: Router,
}

#[allow(dead_code)]
impl TestContext {
    pub fn new() -> Self {
        load_env();
        let pool = create_db_pool();
        let app = build_app(pool.clone());
        Self { pool, app }
    }

    pub async fn request(
        &self,
        method: Method,
        uri: &str,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Option<String>, String) {
        let mut builder = Request::builder().method(method).uri(uri);

        if let Some(cookie_value) = cookie {
            builder = builder.header(header::COOKIE, cookie_value);
        }

        let request = match body {
            Some(json_body) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json_body.to_string()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        };

        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let set_cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).to_string());

        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body_text = String::from_utf8(bytes.to_vec()).unwrap();

        (status, set_cookie, body_text)
    }

    pub async fn post_json<T: Serialize>(
        &self,
        uri: &str,
        cookie: Option<&str>,
        payload: &T,
    ) -> (StatusCode, Option<String>, String) {
        let value = serde_json::to_value(payload).unwrap();
        self.request(Method::POST, uri, cookie, Some(value)).await
    }

    pub async fn get(&self, uri: &str, cookie: Option<&str>) -> (StatusCode, String) {
        let (status, _, body) = self.request(Method::GET, uri, cookie, None).await;
        (status, body)
    }

    pub async fn patch(&self, uri: &str, cookie: Option<&str>) -> (StatusCode, String) {
        let (status, _, body) = self.request(Method::PATCH, uri, cookie, None).await;
        (status, body)
    }

    pub fn parse_json<T: DeserializeOwned>(body: &str) -> T {
        serde_json::from_str(body).unwrap()
    }

    pub fn random_email() -> String {
        format!("{}@email.com", Uuid::new_v4())
    }

    pub fn random_name() -> String {
        Uuid::new_v4().to_string()
    }

    pub fn past_date_years(years: i64) -> NaiveDate {
        Local::now().date_naive() - Duration::days(years * 365)
    }

    pub async fn create_dono_user(&self) -> (Uuid, String) {
        let email = Self::random_email();
        let password = Uuid::new_v4().to_string();
        let payload = json!({
            "email": email,
            "senha": password,
            "dataNascimento": Self::past_date_years(25),
            "nome": "Usuário Nome",
            "sobrenome": "Usuário Sobrenome"
        });

        let (status, cookie, body) = self
            .request(Method::POST, "/user/create-account", None, Some(payload))
            .await;
        assert_eq!(status, StatusCode::OK);
        let parsed: LoginResponse = Self::parse_json(&body);
        (parsed.id_user.unwrap(), cookie.unwrap())
    }

    pub async fn login_user(&self, email: &str, password: &str) -> String {
        let payload = json!({
            "email": email,
            "senha": password
        });

        let (status, cookie, _) = self
            .request(Method::POST, "/user/login", None, Some(payload))
            .await;
        assert_eq!(status, StatusCode::OK);
        cookie.unwrap()
    }

    pub async fn create_random_turma(&self, cookie: &str) -> CreateTurmaResponse {
        let payload = json!({
            "nome": Self::random_name(),
            "tipoTurma": "MEDIO",
            "tamanhoMaximo": 20
        });

        let (status, _, body) = self
            .request(Method::POST, "/turma/create", Some(cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::CREATED);
        Self::parse_json(&body)
    }

    pub async fn create_random_professor(
        &self,
        dono_cookie: &str,
    ) -> (CreateProfessorResponse, String) {
        let email = Self::random_email();
        let password = Uuid::new_v4().to_string();
        let payload = json!({
            "email": email,
            "senha": password,
            "nome": Self::random_name(),
            "sobrenome": Self::random_name(),
            "dataNascimento": Self::past_date_years(30)
        });

        let (status, _, body) = self
            .request(
                Method::POST,
                "/professor/create",
                Some(dono_cookie),
                Some(payload),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED);
        let response: CreateProfessorResponse = Self::parse_json(&body);
        let teacher_cookie = self.login_user(&email, &password).await;
        (response, teacher_cookie)
    }

    pub async fn create_random_periodo(&self, cookie: &str) -> CreatePeriodoResponse {
        let inicio = Local::now().date_naive() - Duration::days(60);
        let fim = Local::now().date_naive();
        let payload = json!({
            "tipoPeriodo": "BIMESTRAL",
            "inicio": inicio,
            "fim": fim
        });

        let (status, _, body) = self
            .request(Method::POST, "/periodo/create", Some(cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::CREATED);
        Self::parse_json(&body)
    }

    pub async fn create_random_materia(
        &self,
        cookie: &str,
        turma_id: Uuid,
        professor_id: Uuid,
    ) -> CreateMateriaResponse {
        let payload = json!({
            "nome": Self::random_name(),
            "professorId": professor_id,
            "turmaId": turma_id
        });

        let (status, _, body) = self
            .request(Method::POST, "/materia/create", Some(cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::CREATED);
        Self::parse_json(&body)
    }

    pub async fn create_random_aluno(&self, cookie: &str, turma_id: Uuid) -> AlunoSample {
        let nome = Self::random_name();
        let nome_pai = "Usuário Nome".to_string();
        let nome_mae = Self::random_name();
        let data_nascimento = Self::past_date_years(22);

        let payload = json!({
            "idTurma": turma_id,
            "nome": nome,
            "dataNascimento": data_nascimento,
            "nomePai": nome_pai,
            "nomeMae": nome_mae
        });

        let (status, _, body) = self
            .request(Method::POST, "/aluno/create", Some(cookie), Some(payload))
            .await;
        assert_eq!(status, StatusCode::CREATED);
        let created: CreateAlunoResponse = Self::parse_json(&body);

        AlunoSample {
            id_aluno: created.id_aluno,
            nome: Some(nome),
            nome_pai: Some(nome_pai),
            nome_mae: Some(nome_mae),
            data_nascimento: Some(data_nascimento),
        }
    }

    pub async fn create_nota(&self, cookie: &str, payload: &NotaAlunoPayload) -> StatusCode {
        let (status, _, _) = self
            .post_json("/aluno/nota-aluno/create", Some(cookie), payload)
            .await;
        status
    }
}
