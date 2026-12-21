use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use diesel::result::Error;
use serde::{Serialize, Serializer};
use validator::ValidationErrors;

#[derive(Serialize, Debug, Clone)]
pub struct AppError {
    #[serde(serialize_with = "serialize_status_code")]
    pub status: StatusCode,
    pub message: String,
}

impl AppError {
    pub fn new_internal_server_error(_e: Option<Error>) -> Self {
        AppError {
            message: "Internal Server Error".to_string(),
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn new_not_found_error() -> Self {
        AppError {
            message: "Não foi encontrado esse recurso".to_string(),
            status: StatusCode::NOT_FOUND,
        }
    }

    pub fn new_bad_request(message: impl Into<String>) -> Self {
        AppError {
            message: message.into(),
            status: StatusCode::BAD_REQUEST,
        }
    }

    pub fn new_unauthorized(message: impl Into<String>) -> Self {
        AppError {
            message: message.into(),
            status: StatusCode::UNAUTHORIZED,
        }
    }

    pub fn new_forbidden(message: impl Into<String>) -> Self {
        AppError {
            message: message.into(),
            status: StatusCode::FORBIDDEN,
        }
    }

    pub fn from_validation_error(err: ValidationErrors) -> Self {
        AppError {
            message: AppError::concatenate_error(err),
            status: StatusCode::BAD_REQUEST,
        }
    }

    pub fn to_tuple(&self) -> (StatusCode, Json<AppError>) {
        (
            self.status,
            Json(AppError {
                message: self.message.clone(),
                status: self.status,
            }),
        )
    }

    fn concatenate_error(err: ValidationErrors) -> String {
        let res: Vec<String> = err
            .field_errors()
            .iter()
            .flat_map(|(field, errors)| {
                errors.iter().map(move |erro| {
                    let message = erro.message.as_deref().unwrap_or(erro.code.as_ref());

                    format!("{}: {}", field, message)
                })
            })
            .collect();

        format!("Invalid Data: {}", res.join(" | "))
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}

impl From<Error> for AppError {
    fn from(err: Error) -> Self {
        match err {
            Error::NotFound => AppError::new_not_found_error(),
            other => AppError::new_internal_server_error(Some(other)),
        }
    }
}

impl From<(StatusCode, Json<AppError>)> for AppError {
    fn from(value: (StatusCode, Json<AppError>)) -> Self {
        value.1.0
    }
}

fn serialize_status_code<S>(status: &StatusCode, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_u16(status.as_u16())
}
