//! Transformation d'une saisie rapide en tâche à créer.

use chrono::NaiveDateTime;
use shared::{Context, NewTask};

use crate::error::{AppError, AppResult};

/// Analyse la saisie et résout le contexte (repli sur Inbox si `#tag` est inconnu).
pub fn build_new_task(input: &str, now: NaiveDateTime, contexts: &[Context]) -> AppResult<NewTask> {
    let parsed = capture::parse(input, now);
    if parsed.title.is_empty() {
        return Err(AppError::Validation(
            "la saisie ne contient pas de titre de tâche".to_owned(),
        ));
    }
    let context =
        capture::resolve_context(parsed.context_tag.as_deref(), contexts).ok_or_else(|| {
            AppError::CorruptData(format!(
                "le contexte de repli « {} » est absent de la base",
                capture::FALLBACK_CONTEXT
            ))
        })?;
    Ok(NewTask {
        context_id: context.id,
        title: parsed.title,
        priority: parsed.priority.unwrap_or_default(),
        due_date: parsed.due_date,
    })
}

#[cfg(test)]
mod tests {
    use shared::Priority;

    use super::*;

    fn now() -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2026-11-30T10:00:00", "%Y-%m-%dT%H:%M:%S")
            .expect("date valide")
    }

    fn contexts() -> Vec<Context> {
        ["Inbox", "École"]
            .into_iter()
            .zip(1..)
            .map(|(name, id)| Context {
                id,
                name: name.to_owned(),
                color_hex: "#737373".to_owned(),
                icon_name: None,
            })
            .collect()
    }

    #[test]
    fn builds_a_task_in_the_tagged_context() {
        let task = build_new_task(
            "Rendre TP Spark vendredi à 14h #ecole !haute",
            now(),
            &contexts(),
        )
        .expect("tâche");

        assert_eq!(task.context_id, 2);
        assert_eq!(task.title, "Rendre TP Spark");
        assert_eq!(task.priority, Priority::High);
        assert_eq!(
            task.due_date,
            NaiveDateTime::parse_from_str("2026-12-04T14:00:00", "%Y-%m-%dT%H:%M:%S").ok()
        );
    }

    #[test]
    fn unknown_tag_goes_to_inbox_with_default_priority() {
        let task = build_new_task("Idée vidéo #inconnu", now(), &contexts()).expect("tâche");
        assert_eq!(task.context_id, 1);
        assert_eq!(task.priority, Priority::Low);
    }

    #[test]
    fn input_without_title_is_rejected() {
        let result = build_new_task("#ecole !haute demain", now(), &contexts());
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn missing_inbox_is_reported() {
        let result = build_new_task("Orpheline", now(), &[]);
        assert!(matches!(result, Err(AppError::CorruptData(_))));
    }
}
