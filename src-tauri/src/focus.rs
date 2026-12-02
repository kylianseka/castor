//! Mode focus : minuteur Pomodoro lié à une tâche et barre flottante.
//!
//! Le décompte tourne côté Rust (tâche `tokio`), indépendamment de l'interface :
//! il reste juste même quand aucune fenêtre n'est visible.

use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use chrono::Utc;
use shared::{FocusPhase, FocusSnapshot, Task, TaskId, event, window};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};
use tauri_plugin_notification::NotificationExt;

use crate::commands::AppState;
use crate::db;
use crate::error::{AppError, AppResult};

/// Marge entre le haut de l'écran et la barre, en pixels logiques.
const BAR_TOP_MARGIN: f64 = 12.0;

/// Fin de phase signalée par `FocusSession::tick`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseEnd {
    WorkFinished,
    BreakFinished,
}

/// Machine à états du Pomodoro, sans horloge : `tick` avance d'une seconde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusSession {
    task_id: TaskId,
    task_title: String,
    context_id: i64,
    phase: FocusPhase,
    remaining_seconds: u32,
    is_paused: bool,
    completed_sessions: u32,
    work_minutes: u32,
    break_minutes: u32,
}

impl FocusSession {
    pub fn start(
        task: &Task,
        work_minutes: u32,
        break_minutes: u32,
        completed_sessions: u32,
    ) -> Self {
        Self {
            task_id: task.id,
            task_title: task.title.clone(),
            context_id: task.context_id,
            phase: FocusPhase::Work,
            remaining_seconds: work_minutes * 60,
            is_paused: false,
            completed_sessions,
            work_minutes,
            break_minutes,
        }
    }

    /// Avance d'une seconde, sauf en pause manuelle. En fin d'effort, la pause
    /// démarre automatiquement ; en fin de pause, un nouvel effort démarre.
    pub fn tick(&mut self) -> Option<PhaseEnd> {
        if self.is_paused {
            return None;
        }
        self.remaining_seconds = self.remaining_seconds.saturating_sub(1);
        if self.remaining_seconds > 0 {
            return None;
        }
        match self.phase {
            FocusPhase::Work => {
                self.completed_sessions += 1;
                self.enter(FocusPhase::Break);
                Some(PhaseEnd::WorkFinished)
            }
            FocusPhase::Break => {
                self.enter(FocusPhase::Work);
                Some(PhaseEnd::BreakFinished)
            }
        }
    }

    pub const fn set_paused(&mut self, paused: bool) {
        self.is_paused = paused;
    }

    /// Écourte la pause ; sans effet pendant l'effort.
    pub fn skip_break(&mut self) {
        if self.phase == FocusPhase::Break {
            self.enter(FocusPhase::Work);
        }
    }

    pub const fn task_id(&self) -> TaskId {
        self.task_id
    }

    pub const fn work_minutes(&self) -> u32 {
        self.work_minutes
    }

    pub fn snapshot(&self) -> FocusSnapshot {
        FocusSnapshot {
            task_id: self.task_id,
            task_title: self.task_title.clone(),
            context_id: self.context_id,
            phase: self.phase,
            remaining_seconds: self.remaining_seconds,
            total_seconds: self.phase_seconds(self.phase),
            is_paused: self.is_paused,
            completed_sessions: self.completed_sessions,
        }
    }

    fn enter(&mut self, phase: FocusPhase) {
        self.phase = phase;
        self.remaining_seconds = self.phase_seconds(phase);
    }

    const fn phase_seconds(&self, phase: FocusPhase) -> u32 {
        match phase {
            FocusPhase::Work => self.work_minutes * 60,
            FocusPhase::Break => self.break_minutes * 60,
        }
    }
}

/// Focus en cours (au plus un), partagé entre les commandes et le minuteur.
#[derive(Default)]
pub struct FocusState(Mutex<Option<FocusSession>>);

impl FocusState {
    pub fn lock(&self) -> AppResult<MutexGuard<'_, Option<FocusSession>>> {
        self.0.lock().map_err(|_| AppError::LockPoisoned)
    }
}

/// Démarre le minuteur de fond : une itération par seconde pendant toute la vie de l'app.
pub fn spawn_ticker(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            if let Err(err) = tick_once(&app) {
                eprintln!("[focus] {err}");
            }
        }
    });
}

fn tick_once(app: &AppHandle) -> AppResult<()> {
    let (snapshot, ended, task_id, work_minutes) = {
        let focus = app.state::<FocusState>();
        let mut guard = focus.lock()?;
        let Some(session) = guard.as_mut() else {
            return Ok(());
        };
        let ended = session.tick();
        (
            session.snapshot(),
            ended,
            session.task_id(),
            session.work_minutes(),
        )
    };
    match ended {
        Some(PhaseEnd::WorkFinished) => {
            let state = app.state::<AppState>();
            db::pomodoro::record(&*state.db()?, task_id, work_minutes, Utc::now())?;
            notify(
                app,
                "Session terminée",
                &format!("Bravo ! Pause de {} min.", snapshot.total_seconds / 60),
            );
        }
        Some(PhaseEnd::BreakFinished) => {
            notify(
                app,
                "Pause terminée",
                &format!("On reprend : {}", snapshot.task_title),
            );
        }
        None => {}
    }
    broadcast(app, Some(snapshot))
}

/// Diffuse l'état du focus à toutes les fenêtres (`None` quand il s'arrête).
pub fn broadcast(app: &AppHandle, snapshot: Option<FocusSnapshot>) -> AppResult<()> {
    app.emit(event::FOCUS_TICK, snapshot)
        .map_err(|err| AppError::Event(err.to_string()))
}

/// Une notification qui échoue ne doit pas interrompre le minuteur : on la journalise.
fn notify(app: &AppHandle, title: &str, body: &str) {
    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        eprintln!("[focus] notification impossible : {err}");
    }
}

/// Affiche la barre à sa dernière position (centrée en haut par défaut) et réduit
/// la fenêtre principale.
pub fn show_bar(app: &AppHandle) -> AppResult<()> {
    let bar = webview_window(app, window::FOCUS)?;
    let saved = db::settings::focus_bar_position(&*app.state::<AppState>().db()?)?;
    match saved {
        Some((x, y)) if is_on_a_monitor(&bar, x, y)? => bar
            .set_position(PhysicalPosition::new(x, y))
            .map_err(window_error)?,
        // Jamais déplacée, ou écran débranché depuis : on la recentre.
        _ => place_top_center(&bar)?,
    }
    bar.show().map_err(window_error)?;
    webview_window(app, window::MAIN)?
        .minimize()
        .map_err(window_error)
}

/// Masque la barre en mémorisant sa position, pour la retrouver au prochain focus.
pub fn hide_bar(app: &AppHandle) -> AppResult<()> {
    let bar = webview_window(app, window::FOCUS)?;
    if bar.is_visible().map_err(window_error)? {
        let position = bar.outer_position().map_err(window_error)?;
        db::settings::save_focus_bar_position(
            &*app.state::<AppState>().db()?,
            position.x,
            position.y,
        )?;
    }
    bar.hide().map_err(window_error)
}

/// Ramène la fenêtre principale au premier plan.
pub fn restore_main(app: &AppHandle) -> AppResult<()> {
    let main = webview_window(app, window::MAIN)?;
    main.unminimize().map_err(window_error)?;
    main.show().map_err(window_error)?;
    main.set_focus().map_err(window_error)
}

fn place_top_center(bar: &WebviewWindow) -> AppResult<()> {
    let monitor = bar
        .current_monitor()
        .map_err(window_error)?
        .or(bar.primary_monitor().map_err(window_error)?);
    let Some(monitor) = monitor else {
        return Ok(());
    };
    let bar_width = i64::from(bar.outer_size().map_err(window_error)?.width);
    let screen_width = i64::from(monitor.size().width);
    let x = i64::from(monitor.position().x) + (screen_width - bar_width) / 2;
    let margin = BAR_TOP_MARGIN * monitor.scale_factor();
    #[allow(
        clippy::cast_possible_truncation,
        reason = "une marge de quelques dizaines de pixels tient dans un i64"
    )]
    let y = i64::from(monitor.position().y) + margin.round() as i64;
    let to_i32 = |value: i64| i32::try_from(value).unwrap_or_default();
    bar.set_position(PhysicalPosition::new(to_i32(x), to_i32(y)))
        .map_err(window_error)
}

/// Vrai si le point appartient à l'un des écrans actuellement branchés.
fn is_on_a_monitor(bar: &WebviewWindow, x: i32, y: i32) -> AppResult<bool> {
    let monitors = bar.available_monitors().map_err(window_error)?;
    Ok(monitors.iter().any(|monitor| {
        let origin = monitor.position();
        let size = monitor.size();
        let inside = |value: i32, start: i32, length: u32| {
            let value = i64::from(value);
            let start = i64::from(start);
            value >= start && value < start + i64::from(length)
        };
        inside(x, origin.x, size.width) && inside(y, origin.y, size.height)
    }))
}

fn webview_window(app: &AppHandle, label: &str) -> AppResult<WebviewWindow> {
    app.get_webview_window(label)
        .ok_or_else(|| AppError::Window(format!("fenêtre « {label} » introuvable")))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "utilisée comme `map_err`, qui fournit l'erreur par valeur"
)]
fn window_error(err: tauri::Error) -> AppError {
    AppError::Window(err.to_string())
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use shared::Priority;

    use super::*;

    fn task() -> Task {
        Task {
            id: 7,
            context_id: 2,
            project_id: None,
            title: "Rapport M2".to_owned(),
            priority: Priority::High,
            is_frog: true,
            is_completed: false,
            due_date: None,
            estimated_minutes: None,
            created_at: DateTime::parse_from_rfc3339("2026-11-30T08:00:00Z")
                .expect("date valide")
                .with_timezone(&Utc),
            resources: Vec::new(),
        }
    }

    fn run(session: &mut FocusSession, seconds: u32) -> Vec<PhaseEnd> {
        (0..seconds).filter_map(|_| session.tick()).collect()
    }

    #[test]
    fn work_then_break_then_work_again() {
        let mut session = FocusSession::start(&task(), 2, 1, 3);
        assert_eq!(session.snapshot().remaining_seconds, 120);

        assert_eq!(run(&mut session, 119), Vec::new());
        assert_eq!(run(&mut session, 1), [PhaseEnd::WorkFinished]);
        let on_break = session.snapshot();
        assert_eq!(on_break.phase, FocusPhase::Break);
        assert_eq!(on_break.remaining_seconds, 60);
        assert_eq!(on_break.completed_sessions, 4);

        assert_eq!(run(&mut session, 60), [PhaseEnd::BreakFinished]);
        assert_eq!(session.snapshot().phase, FocusPhase::Work);
        assert_eq!(session.snapshot().remaining_seconds, 120);
    }

    #[test]
    fn paused_session_does_not_move() {
        let mut session = FocusSession::start(&task(), 25, 5, 0);
        session.set_paused(true);
        assert_eq!(run(&mut session, 600), Vec::new());
        assert_eq!(session.snapshot().remaining_seconds, 25 * 60);

        session.set_paused(false);
        run(&mut session, 10);
        assert_eq!(session.snapshot().remaining_seconds, 25 * 60 - 10);
    }

    #[test]
    fn skipping_only_shortens_breaks() {
        let mut session = FocusSession::start(&task(), 1, 5, 0);
        session.skip_break();
        assert_eq!(session.snapshot().phase, FocusPhase::Work);
        assert_eq!(session.snapshot().remaining_seconds, 60);

        run(&mut session, 60);
        assert_eq!(session.snapshot().phase, FocusPhase::Break);
        session.skip_break();
        assert_eq!(session.snapshot().phase, FocusPhase::Work);
        assert_eq!(session.snapshot().remaining_seconds, 60);
    }

    #[test]
    fn snapshot_reports_the_total_of_the_current_phase() {
        let mut session = FocusSession::start(&task(), 25, 5, 0);
        assert_eq!(session.snapshot().total_seconds, 1500);
        run(&mut session, 1500);
        assert_eq!(session.snapshot().total_seconds, 300);
    }
}
