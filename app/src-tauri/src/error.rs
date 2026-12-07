use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// Application error returned to the frontend as `{ code, message }`.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("Error de disco: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error de base de datos: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("Error de migración: {0}")]
    Migration(#[from] refinery::Error),
    #[error("{0}")]
    Import(String),
    #[error("Operación cancelada")]
    Cancelled,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Validation(_) => "VALIDATION",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Conflict(_) => "CONFLICT",
            AppError::Io(_) => "IO",
            AppError::Db(_) | AppError::Migration(_) => "DB",
            AppError::Import(_) => "IMPORT",
            AppError::Cancelled => "CANCELLED",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_code_and_message() {
        let json =
            serde_json::to_value(AppError::Validation("El nombre es obligatorio".into())).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "code": "VALIDATION", "message": "El nombre es obligatorio" })
        );
    }

    #[test]
    fn maps_io_errors_to_io_code() {
        let err: AppError = std::io::Error::new(std::io::ErrorKind::NotFound, "x").into();
        assert_eq!(err.code(), "IO");
    }

    #[test]
    fn maps_sqlite_errors_to_db_code() {
        let err: AppError = rusqlite::Error::InvalidQuery.into();
        assert_eq!(err.code(), "DB");
    }
}
