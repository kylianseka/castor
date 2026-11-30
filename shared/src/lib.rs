//! Contrat IPC entre le backend Tauri et le frontend Leptos.
//!
//! Les types métier et les arguments de chaque commande Tauri sont définis ici,
//! afin que les deux côtés restent synchronisés à la compilation.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

pub type ContextId = i64;
pub type ProjectId = i64;
pub type TaskId = i64;

/// Noms des commandes Tauri, partagés pour éviter les fautes de frappe côté frontend.
pub mod command {
    pub const LIST_CONTEXTS: &str = "list_contexts";
    pub const LIST_TASKS: &str = "list_tasks";
    pub const CREATE_TASK: &str = "create_task";
    pub const TOGGLE_TASK_COMPLETED: &str = "toggle_task_completed";
    pub const DELETE_TASK: &str = "delete_task";
    pub const GET_TODAY: &str = "get_today";
    pub const SET_FROG: &str = "set_frog";
    pub const CLEAR_FROG: &str = "clear_frog";
    pub const CAPTURE_TASK: &str = "capture_task";
    pub const HIDE_CAPTURE_WINDOW: &str = "hide_capture_window";
}

/// Libellés des fenêtres déclarées dans `tauri.conf.json`.
pub mod window {
    pub const MAIN: &str = "main";
    pub const CAPTURE: &str = "capture";
}

/// Noms des événements émis par le backend.
pub mod event {
    pub const TASKS_CHANGED: &str = "tasks-changed";
}

/// Domaine d'activité (méthode PARA) : École, Salarié, Perso…
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    pub id: ContextId,
    pub name: String,
    pub color_hex: String,
    pub icon_name: Option<String>,
}

/// Priorité d'une tâche, stockée en base sous forme de niveau 1 à 3.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    #[default]
    Low,
    Medium,
    High,
}

impl Priority {
    pub const fn level(self) -> u8 {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }

    pub const fn from_level(level: i64) -> Option<Self> {
        match level {
            1 => Some(Self::Low),
            2 => Some(Self::Medium),
            3 => Some(Self::High),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Basse",
            Self::Medium => "Moyenne",
            Self::High => "Haute",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub context_id: ContextId,
    pub project_id: Option<ProjectId>,
    pub title: String,
    pub priority: Priority,
    pub is_frog: bool,
    pub is_completed: bool,
    /// Échéance en heure locale (l'utilisateur pense « vendredi 14h », pas en UTC).
    pub due_date: Option<NaiveDateTime>,
    pub estimated_minutes: Option<u32>,
    pub created_at: DateTime<Utc>,
}

/// Données saisies pour créer une tâche ; le backend valide et complète le reste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewTask {
    pub context_id: ContextId,
    pub title: String,
    pub priority: Priority,
    pub due_date: Option<NaiveDateTime>,
}

/// Contenu de l'écran « Aujourd'hui » : la grenouille, puis les tâches à échéance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodayView {
    pub frog: Option<Task>,
    pub tasks: Vec<Task>,
}

/// Charge utile de l'événement `tasks-changed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasksChanged {
    pub context_id: ContextId,
}

/// Arguments des commandes. Tauri attend des clés en camelCase correspondant
/// aux noms des paramètres Rust de chaque commande.
pub mod args {
    use serde::{Deserialize, Serialize};

    use super::{ContextId, NewTask, TaskId};

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ListTasks {
        pub context_id: ContextId,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CreateTask {
        pub input: NewTask,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ById {
        pub id: TaskId,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CaptureTask {
        pub input: String,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_level_round_trips() {
        for priority in [Priority::Low, Priority::Medium, Priority::High] {
            assert_eq!(
                Priority::from_level(i64::from(priority.level())),
                Some(priority)
            );
        }
        assert_eq!(Priority::from_level(0), None);
        assert_eq!(Priority::from_level(4), None);
    }

    #[test]
    fn priority_serializes_lowercase() {
        assert_eq!(
            serde_json::to_value(Priority::High).expect("serialisation"),
            serde_json::json!("high")
        );
    }

    #[test]
    fn list_tasks_args_use_camel_case_key() {
        let json = serde_json::to_value(args::ListTasks { context_id: 3 }).expect("serialisation");
        assert_eq!(json, serde_json::json!({ "contextId": 3 }));
    }

    #[test]
    fn task_round_trips_with_iso_dates() {
        let task = Task {
            id: 1,
            context_id: 2,
            project_id: None,
            title: "Rendre TP Spark".to_owned(),
            priority: Priority::High,
            is_frog: false,
            is_completed: false,
            due_date: NaiveDateTime::parse_from_str("2026-12-04T14:00:00", "%Y-%m-%dT%H:%M:%S")
                .ok(),
            estimated_minutes: Some(90),
            created_at: DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
                .expect("date valide")
                .with_timezone(&Utc),
        };

        let json = serde_json::to_value(&task).expect("serialisation");
        assert_eq!(json["due_date"], "2026-12-04T14:00:00");

        let decoded: Task = serde_json::from_value(json).expect("deserialisation");
        assert_eq!(decoded, task);
    }
}
