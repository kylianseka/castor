use serde::{Serialize, Serializer};

/// Erreur renvoyée par les commandes Tauri, sérialisée en message lisible pour le frontend.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("erreur de base de données : {0}")]
    Database(#[from] rusqlite::Error),
    #[error("échec de la migration du schéma : {0}")]
    Migration(#[from] rusqlite_migration::Error),
    #[error("{0}")]
    Validation(String),
    #[error("{entity} introuvable (id {id})")]
    NotFound { entity: &'static str, id: i64 },
    #[error("donnée corrompue en base : {0}")]
    CorruptData(String),
    #[error("accès concurrent à la base impossible (verrou empoisonné)")]
    LockPoisoned,
    #[error("échec d'émission de l'événement : {0}")]
    Event(String),
    #[error("opération sur la fenêtre impossible : {0}")]
    Window(String),
    #[error("chemin introuvable : {0} (déplacé ou renommé ?)")]
    ResourceMissing(String),
    #[error("ouverture impossible : {0}")]
    Launch(String),
    #[error("raccourci global : {0}")]
    Shortcut(String),
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
