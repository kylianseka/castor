//! Parseur de saisie rapide en langage naturel (français).
//!
//! « Rendre TP Spark vendredi à 14h #ecole !haute » donne le titre « Rendre TP Spark »,
//! une échéance vendredi 14:00, le contexte `ecole` et la priorité haute.
//! Tout mot non reconnu reste dans le titre : la saisie n'est jamais rejetée.

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime};
use shared::{Context, Priority};

/// Contexte utilisé quand `#tag` est absent ou ne correspond à aucun contexte.
pub const FALLBACK_CONTEXT: &str = "Inbox";

/// Heure retenue quand seule une date est saisie (« vendredi »).
const DEFAULT_DUE_TIME: (u32, u32) = (18, 0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCapture {
    pub title: String,
    pub context_tag: Option<String>,
    pub priority: Option<Priority>,
    pub due_date: Option<NaiveDateTime>,
}

/// Analyse la saisie. `now` est l'heure locale, référence des dates relatives.
pub fn parse(input: &str, now: NaiveDateTime) -> ParsedCapture {
    let words: Vec<&str> = input.split_whitespace().collect();
    let today = now.date();
    let mut title_words = Vec::with_capacity(words.len());
    let mut context_tag = None;
    let mut priority = None;
    let mut day = None;
    let mut time = None;
    let mut index = 0;

    while index < words.len() {
        let word = words[index];
        let next = words.get(index + 1).copied();

        if context_tag.is_none()
            && let Some(tag) = word.strip_prefix('#').filter(|tag| !tag.is_empty())
        {
            context_tag = Some(tag.to_owned());
            index += 1;
        } else if priority.is_none()
            && let Some(level) = word.strip_prefix('!').and_then(parse_priority)
        {
            priority = Some(level);
            index += 1;
        } else if time.is_none()
            && is_time_connector(word)
            && let Some(parsed) = next.and_then(parse_time)
        {
            time = Some(parsed);
            index += 2;
        } else if time.is_none()
            && let Some(parsed) = parse_time(word)
        {
            time = Some(parsed);
            index += 1;
        } else if day.is_none()
            && is_date_connector(word)
            && let Some(parsed) = next.and_then(|candidate| parse_day(candidate, today))
        {
            day = Some(parsed);
            index += 2;
        } else if day.is_none()
            && let Some(parsed) = parse_day(word, today)
        {
            day = Some(parsed);
            index += 1;
        } else {
            title_words.push(word);
            index += 1;
        }
    }

    let due_date = match (day, time) {
        (Some(day), Some(time)) => Some(day.and_time(time)),
        (Some(day), None) => default_time().map(|time| day.and_time(time)),
        (None, Some(time)) => Some(today.and_time(time)),
        (None, None) => None,
    };

    ParsedCapture {
        title: title_words.join(" "),
        context_tag,
        priority,
        due_date,
    }
}

/// Retrouve le contexte désigné par `#tag`, sans tenir compte de la casse ni des
/// accents (`#ecole` désigne « École »). Repli sur Inbox si le tag est absent ou inconnu.
pub fn resolve_context<'a>(tag: Option<&str>, contexts: &'a [Context]) -> Option<&'a Context> {
    let by_name = |name: &str| {
        let wanted = normalize(name);
        contexts
            .iter()
            .find(|context| normalize(&context.name) == wanted)
    };
    tag.and_then(by_name).or_else(|| by_name(FALLBACK_CONTEXT))
}

fn parse_priority(raw: &str) -> Option<Priority> {
    match normalize(raw).as_str() {
        "haute" | "high" | "h" | "3" | "urgent" => Some(Priority::High),
        "moyenne" | "medium" | "m" | "2" => Some(Priority::Medium),
        "basse" | "low" | "b" | "1" => Some(Priority::Low),
        _ => None,
    }
}

fn is_time_connector(word: &str) -> bool {
    matches!(normalize(word).as_str(), "a" | "vers")
}

fn is_date_connector(word: &str) -> bool {
    matches!(normalize(word).as_str(), "le" | "ce" | "pour")
}

/// « 14h », « 14h30 », « 9h05 », « 14:30 ».
fn parse_time(raw: &str) -> Option<NaiveTime> {
    let word = normalize(raw);
    let (hours, minutes) = word.split_once('h').or_else(|| word.split_once(':'))?;
    let hours: u32 = parse_digits(hours, 2)?;
    let minutes: u32 = if minutes.is_empty() {
        0
    } else if minutes.len() == 2 {
        parse_digits(minutes, 2)?
    } else {
        return None;
    };
    NaiveTime::from_hms_opt(hours, minutes, 0)
}

/// « aujourd'hui », « demain », « après-demain », un jour de la semaine, « 24/12 », « 24/12/2026 ».
fn parse_day(raw: &str, today: NaiveDate) -> Option<NaiveDate> {
    let word = normalize(raw);
    match word.as_str() {
        "aujourdhui" => return Some(today),
        "demain" => return today.checked_add_days(Days::new(1)),
        "apres-demain" => return today.checked_add_days(Days::new(2)),
        _ => {}
    }
    if let Some(weekday) = parse_weekday(&word) {
        let ahead = (7 + weekday - today.weekday().num_days_from_monday()) % 7;
        return today.checked_add_days(Days::new(u64::from(ahead)));
    }
    parse_numeric_date(&word, today)
}

/// Numéro du jour (0 = lundi) d'un nom de jour.
fn parse_weekday(word: &str) -> Option<u32> {
    const WEEKDAYS: [&str; 7] = [
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ];
    WEEKDAYS
        .iter()
        .position(|name| *name == word)
        .and_then(|index| u32::try_from(index).ok())
}

/// Sans année, une date déjà passée désigne l'année suivante.
fn parse_numeric_date(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    let mut parts = word.split('/');
    let day: u32 = parse_digits(parts.next()?, 2)?;
    let month: u32 = parse_digits(parts.next()?, 2)?;
    let year = match parts.next() {
        Some(raw) => Some(parse_digits::<i32>(raw, 4)?),
        None => None,
    };
    if parts.next().is_some() {
        return None;
    }
    if let Some(year) = year {
        return NaiveDate::from_ymd_opt(year, month, day);
    }
    let this_year = NaiveDate::from_ymd_opt(today.year(), month, day)?;
    if this_year >= today {
        Some(this_year)
    } else {
        NaiveDate::from_ymd_opt(today.year() + 1, month, day)
    }
}

/// Analyse un entier de `max_len` chiffres au plus (refuse signes et espaces).
fn parse_digits<T: std::str::FromStr>(raw: &str, max_len: usize) -> Option<T> {
    if raw.is_empty() || raw.len() > max_len || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok()
}

fn default_time() -> Option<NaiveTime> {
    NaiveTime::from_hms_opt(DEFAULT_DUE_TIME.0, DEFAULT_DUE_TIME.1, 0)
}

/// Minuscules sans accents ni apostrophes, ponctuation finale retirée.
fn normalize(raw: &str) -> String {
    raw.trim_end_matches([',', '.', ';', '!', '?'])
        .chars()
        .filter(|character| !matches!(character, '\'' | '’'))
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lundi 30 novembre 2026, 10:00.
    fn monday_morning() -> NaiveDateTime {
        at("2026-11-30T10:00:00")
    }

    fn at(raw: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S").expect("date valide")
    }

    fn contexts() -> Vec<Context> {
        ["Inbox", "École", "Salarié", "Perso"]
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
    fn parses_the_reference_example_from_the_scoping_report() {
        let parsed = parse(
            "Rendre TP Spark vendredi à 14h #ecole !haute",
            monday_morning(),
        );

        assert_eq!(parsed.title, "Rendre TP Spark");
        assert_eq!(parsed.due_date, Some(at("2026-12-04T14:00:00")));
        assert_eq!(parsed.context_tag.as_deref(), Some("ecole"));
        assert_eq!(parsed.priority, Some(Priority::High));

        let contexts = contexts();
        let context = resolve_context(parsed.context_tag.as_deref(), &contexts);
        assert_eq!(context.map(|c| c.name.as_str()), Some("École"));
    }

    #[test]
    fn unknown_or_missing_context_falls_back_to_inbox() {
        let contexts = contexts();
        assert_eq!(
            resolve_context(Some("inconnu"), &contexts).map(|c| c.name.as_str()),
            Some("Inbox")
        );
        assert_eq!(
            resolve_context(None, &contexts).map(|c| c.name.as_str()),
            Some("Inbox")
        );
        assert_eq!(
            resolve_context(Some("SALARIE"), &contexts).map(|c| c.name.as_str()),
            Some("Salarié")
        );
    }

    #[test]
    fn tokens_are_recognised_anywhere_in_the_sentence() {
        let parsed = parse("#ecole !haute Rendre devoir vendredi 18h", monday_morning());

        assert_eq!(parsed.title, "Rendre devoir");
        assert_eq!(parsed.due_date, Some(at("2026-12-04T18:00:00")));
        assert_eq!(parsed.priority, Some(Priority::High));
    }

    #[test]
    fn date_without_time_defaults_to_end_of_afternoon() {
        let parsed = parse("Terminer TP Spark vendredi #ecole", monday_morning());
        assert_eq!(parsed.title, "Terminer TP Spark");
        assert_eq!(parsed.due_date, Some(at("2026-12-04T18:00:00")));
    }

    #[test]
    fn time_without_date_means_today() {
        assert_eq!(
            parse("Appel client 14:30", monday_morning()).due_date,
            Some(at("2026-11-30T14:30:00"))
        );
    }

    #[test]
    fn relative_days_are_understood() {
        let now = monday_morning();
        assert_eq!(
            parse("x aujourd'hui", now).due_date,
            Some(at("2026-11-30T18:00:00"))
        );
        assert_eq!(
            parse("x demain 9h30", now).due_date,
            Some(at("2026-12-01T09:30:00"))
        );
        assert_eq!(
            parse("x après-demain", now).due_date,
            Some(at("2026-12-02T18:00:00"))
        );
        assert_eq!(
            parse("x lundi", now).due_date,
            Some(at("2026-11-30T18:00:00"))
        );
        assert_eq!(
            parse("x ce dimanche", now).due_date,
            Some(at("2026-12-06T18:00:00"))
        );
    }

    #[test]
    fn numeric_dates_roll_over_to_next_year_when_past() {
        let now = monday_morning();
        assert_eq!(
            parse("x 24/12", now).due_date,
            Some(at("2026-12-24T18:00:00"))
        );
        assert_eq!(
            parse("x 15/01", now).due_date,
            Some(at("2027-01-15T18:00:00"))
        );
        assert_eq!(
            parse("x 15/01/2028", now).due_date,
            Some(at("2028-01-15T18:00:00"))
        );
    }

    #[test]
    fn invalid_or_unknown_tokens_stay_in_the_title() {
        let parsed = parse("Note 31/02 à 25h !inconnu #perso #extra", monday_morning());

        assert_eq!(parsed.title, "Note 31/02 à 25h !inconnu #extra");
        assert_eq!(parsed.due_date, None);
        assert_eq!(parsed.priority, None);
        assert_eq!(parsed.context_tag.as_deref(), Some("perso"));
    }

    #[test]
    fn priority_aliases_and_punctuation_are_accepted() {
        let now = monday_morning();
        assert_eq!(parse("x !Moyenne", now).priority, Some(Priority::Medium));
        assert_eq!(parse("x !1", now).priority, Some(Priority::Low));
        assert_eq!(
            parse("x demain,", now).due_date,
            Some(at("2026-12-01T18:00:00"))
        );
    }

    #[test]
    fn plain_text_is_kept_verbatim_with_collapsed_spaces() {
        let parsed = parse("  Acheter   du pain  ", monday_morning());
        assert_eq!(
            parsed,
            ParsedCapture {
                title: "Acheter du pain".to_owned(),
                context_tag: None,
                priority: None,
                due_date: None,
            }
        );
    }
}
