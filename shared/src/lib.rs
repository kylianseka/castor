//! Contrat IPC entre le backend Tauri et le frontend Leptos.
//!
//! Les types métier et les arguments de chaque commande Tauri sont définis ici,
//! afin que les deux côtés restent synchronisés à la compilation.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

pub type ContextId = i64;
pub type ProjectId = i64;
pub type TaskId = i64;
pub type ResourceId = i64;

/// Noms des commandes Tauri, partagés pour éviter les fautes de frappe côté frontend.
pub mod command {
    pub const LIST_CONTEXTS: &str = "list_contexts";
    pub const LIST_TASKS: &str = "list_tasks";
    pub const LIST_OPEN_TASKS: &str = "list_open_tasks";
    pub const CREATE_TASK: &str = "create_task";
    pub const TOGGLE_TASK_COMPLETED: &str = "toggle_task_completed";
    pub const DELETE_TASK: &str = "delete_task";
    pub const GET_TODAY: &str = "get_today";
    pub const SET_FROG: &str = "set_frog";
    pub const CLEAR_FROG: &str = "clear_frog";
    pub const CAPTURE_TASK: &str = "capture_task";
    pub const HIDE_CAPTURE_WINDOW: &str = "hide_capture_window";
    pub const LINK_RESOURCE: &str = "link_resource";
    pub const RELINK_RESOURCE: &str = "relink_resource";
    pub const UNLINK_RESOURCE: &str = "unlink_resource";
    pub const OPEN_RESOURCE: &str = "open_resource";
    pub const OPEN_TASK_WORKSPACE: &str = "open_task_workspace";
    pub const CREATE_CONTEXT: &str = "create_context";
    pub const UPDATE_CONTEXT: &str = "update_context";
    pub const DELETE_CONTEXT: &str = "delete_context";
    pub const COUNT_CONTEXT_TASKS: &str = "count_context_tasks";
    pub const GET_SETTINGS: &str = "get_settings";
    pub const UPDATE_SETTINGS: &str = "update_settings";
    pub const PICK_VSCODE_PATH: &str = "pick_vscode_path";
    pub const START_FOCUS: &str = "start_focus";
    pub const PAUSE_FOCUS: &str = "pause_focus";
    pub const RESUME_FOCUS: &str = "resume_focus";
    pub const SKIP_BREAK: &str = "skip_break";
    pub const STOP_FOCUS: &str = "stop_focus";
    pub const GET_FOCUS_STATE: &str = "get_focus_state";
    pub const SHOW_FOCUS_BAR: &str = "show_focus_bar";
    pub const EXPAND_FOCUS: &str = "expand_focus";
}

/// Contexte de repli de la capture rapide : il ne peut être ni renommé ni supprimé.
pub const FALLBACK_CONTEXT: &str = "Inbox";

/// Couleurs proposées pour les contextes (nuances 600 de Tailwind).
pub const CONTEXT_PALETTE: [&str; 10] = [
    "#737373", "#DC2626", "#EA580C", "#D97706", "#16A34A", "#0D9488", "#2563EB", "#4F46E5",
    "#9333EA", "#DB2777",
];

/// Réglages de l'application, stockés dans la table `app_settings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: Theme,
    /// Format `global-hotkey`, par exemple `shift+control+Space`.
    pub capture_shortcut: String,
    pub pomodoro_work_minutes: u32,
    pub pomodoro_break_minutes: u32,
    pub folder_opener: FolderOpener,
    /// Chemin de `Code.exe` ; détecté automatiquement s'il est absent.
    pub vscode_path: Option<String>,
    /// Ouvre les dossiers et fichiers liés quand un focus démarre.
    pub focus_opens_workspace: bool,
}

/// Bornes communes aux durées Pomodoro, en minutes.
pub const POMODORO_MINUTES_RANGE: std::ops::RangeInclusive<u32> = 1..=120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Theme {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.as_str() == raw)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Clair",
            Self::Dark => "Sombre",
            Self::System => "Système",
        }
    }
}

/// Application qui ouvre les dossiers liés (les fichiers gardent leur application par défaut).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FolderOpener {
    Explorer,
    #[serde(rename = "vscode")]
    VsCode,
}

impl FolderOpener {
    pub const ALL: [Self; 2] = [Self::Explorer, Self::VsCode];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Explorer => "explorer",
            Self::VsCode => "vscode",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|opener| opener.as_str() == raw)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Explorer => "Explorateur Windows",
            Self::VsCode => "Visual Studio Code",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusPhase {
    Work,
    Break,
}

impl FocusPhase {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Work => "Effort",
            Self::Break => "Pause",
        }
    }
}

/// Photographie du focus en cours, diffusée chaque seconde aux fenêtres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusSnapshot {
    pub task_id: TaskId,
    pub task_title: String,
    pub context_id: ContextId,
    pub phase: FocusPhase,
    pub remaining_seconds: u32,
    pub total_seconds: u32,
    pub is_paused: bool,
    /// Sessions d'effort terminées sur cette tâche, historique compris.
    pub completed_sessions: u32,
}

/// Nom et couleur saisis pour créer ou modifier un contexte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextInput {
    pub name: String,
    pub color_hex: String,
}

/// Libellés des fenêtres déclarées dans `tauri.conf.json`.
pub mod window {
    pub const MAIN: &str = "main";
    pub const CAPTURE: &str = "capture";
    pub const FOCUS: &str = "focus";
}

/// Noms des événements émis par le backend.
pub mod event {
    pub const TASKS_CHANGED: &str = "tasks-changed";
    /// Contextes créés, modifiés ou supprimés (la charge utile est vide).
    pub const CONTEXTS_CHANGED: &str = "contexts-changed";
    /// Réglages modifiés : la charge utile est le nouvel `AppSettings`.
    pub const SETTINGS_CHANGED: &str = "settings-changed";
    /// État du focus chaque seconde : `Option<FocusSnapshot>` (`None` = aucun focus).
    pub const FOCUS_TICK: &str = "focus-tick";
    /// La barre flottante demande l'écran Focus plein dans la fenêtre principale.
    pub const FOCUS_EXPANDED: &str = "focus-expanded";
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
    /// Dossiers et fichiers locaux liés : l'« espace de travail » de la tâche.
    pub resources: Vec<LocalResource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceKind {
    Folder,
    File,
}

impl ResourceKind {
    /// Valeur stockée dans la colonne `resource_type`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Folder => "folder",
            Self::File => "file",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "folder" => Some(Self::Folder),
            "file" => Some(Self::File),
            _ => None,
        }
    }
}

/// Ressource locale liée à une tâche, sans déplacer l'original sur le disque.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalResource {
    pub id: ResourceId,
    pub task_id: TaskId,
    pub kind: ResourceKind,
    /// Chemin absolu Windows, par exemple `D:\M2_Data\TP_Spark`.
    pub path: String,
    pub label: Option<String>,
    /// Faux si le chemin a été déplacé ou renommé depuis la liaison.
    pub exists: bool,
}

impl LocalResource {
    /// Libellé personnalisé, sinon dernier segment du chemin.
    pub fn display_name(&self) -> &str {
        self.label.as_deref().unwrap_or_else(|| {
            self.path
                .trim_end_matches(['\\', '/'])
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or(&self.path)
        })
    }
}

/// Bilan de l'ouverture d'un espace de travail : les chemins absents sont signalés,
/// sans empêcher l'ouverture des autres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenReport {
    pub opened: usize,
    pub missing: Vec<String>,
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

    use super::{AppSettings, ContextId, ContextInput, NewTask, ResourceId, ResourceKind, TaskId};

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

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct LinkResource {
        pub task_id: TaskId,
        pub kind: ResourceKind,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ByTaskId {
        pub task_id: TaskId,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ByResourceId {
        pub id: ResourceId,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ByContextId {
        pub id: ContextId,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct CreateContext {
        pub input: ContextInput,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct UpdateContext {
        pub id: ContextId,
        pub input: ContextInput,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct UpdateSettings {
        pub settings: AppSettings,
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
            resources: vec![LocalResource {
                id: 7,
                task_id: 1,
                kind: ResourceKind::Folder,
                path: r"D:\M2_Data\TP_Spark".to_owned(),
                label: None,
                exists: true,
            }],
        };

        let json = serde_json::to_value(&task).expect("serialisation");
        assert_eq!(json["due_date"], "2026-12-04T14:00:00");
        assert_eq!(json["resources"][0]["kind"], "folder");

        let decoded: Task = serde_json::from_value(json).expect("deserialisation");
        assert_eq!(decoded, task);
    }

    #[test]
    fn settings_enums_match_database_and_ipc_values() {
        for theme in Theme::ALL {
            assert_eq!(Theme::parse(theme.as_str()), Some(theme));
            assert_eq!(
                serde_json::to_value(theme).expect("serialisation"),
                theme.as_str()
            );
        }
        for opener in FolderOpener::ALL {
            assert_eq!(FolderOpener::parse(opener.as_str()), Some(opener));
            assert_eq!(
                serde_json::to_value(opener).expect("serialisation"),
                opener.as_str()
            );
        }
    }

    #[test]
    fn palette_colors_are_valid_hex() {
        for color in CONTEXT_PALETTE {
            assert_eq!(color.len(), 7);
            assert!(color.starts_with('#'));
            assert!(color[1..].bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn resource_kind_matches_database_values() {
        for kind in [ResourceKind::Folder, ResourceKind::File] {
            assert_eq!(ResourceKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ResourceKind::parse("url"), None);
    }

    #[test]
    fn display_name_prefers_label_then_last_path_segment() {
        let mut resource = LocalResource {
            id: 1,
            task_id: 1,
            kind: ResourceKind::Folder,
            path: r"D:\M2_Data\TP_Spark\".to_owned(),
            label: None,
            exists: true,
        };
        assert_eq!(resource.display_name(), "TP_Spark");

        resource.path = r"C:\Cours\sujet.pdf".to_owned();
        assert_eq!(resource.display_name(), "sujet.pdf");

        resource.label = Some("Sujet du TP".to_owned());
        assert_eq!(resource.display_name(), "Sujet du TP");
    }
}
