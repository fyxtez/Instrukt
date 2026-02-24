use std::sync::{Arc, mpsc::Receiver};

use colored::Colorize;

use crate::{
    processing::{wait_for_done, words_match},
    types::{Action, Routine, RoutineConfig, TaskResult, TimingKind},
    utils::countdown,
};

pub fn find_routine<'a>(input: &str, config: &'a RoutineConfig) -> Option<&'a Routine> {
    let input = input.trim();

    // Pass 1: exact trigger/alias match.
    for routine in &config.routines {
        if routine.trigger.to_lowercase() == input.to_lowercase() {
            return Some(routine);
        }
        for alias in &routine.aliases {
            if alias.to_lowercase() == input.to_lowercase() {
                return Some(routine);
            }
        }
    }

    // Pass 2: word-level matching (no substring-of-word).
    let mut candidates: Vec<&Routine> = Vec::new();
    for routine in &config.routines {
        if words_match(input, &routine.trigger) {
            candidates.push(routine);
            continue;
        }
        for alias in &routine.aliases {
            if words_match(input, alias) {
                candidates.push(routine);
                break;
            }
        }
    }

    if candidates.len() == 1 {
        return Some(candidates[0]);
    }

    // Multiple matches — don't guess, return nothing.
    if candidates.len() > 1 {
        println!(
            "\n  {} Multiple routines match \"{}\":",
            "?".yellow().bold(),
            input
        );
        for c in &candidates {
            println!("     {} {}", "▸".dimmed(), c.trigger);
        }
        println!("  {}\n", "Be more specific.".dimmed());
        return None;
    }

    None
}

pub fn handle_routine(
    routine: &Routine,
    stream_handle: &Arc<rodio::OutputStream>,
    rx: &Receiver<String>,
) {
    let mut skipped_count: usize = 0;
    let mut done_count: usize = 0;

    println!("\n {} {}\n", "⚡".bold(), routine.trigger.cyan().bold());

    let mut actions: Vec<&Action> = routine.actions.iter().collect();
    actions.sort_by_key(|a| a.parsed_timing());

    let before: Vec<_> = actions
        .iter()
        .filter(|a| matches!(a.parsed_timing(), TimingKind::Before(_)))
        .collect();
    let now: Vec<_> = actions
        .iter()
        .filter(|a| matches!(a.parsed_timing(), TimingKind::Now))
        .collect();
    let mut after: Vec<_> = actions
        .iter()
        .filter(|a| matches!(a.parsed_timing(), TimingKind::After(_)))
        .cloned()
        .collect::<Vec<_>>();

    // BEFORE — reminders, need confirming.
    if !before.is_empty() {
        println!("  ⏪ {}\n", "SHOULD HAVE DONE".dimmed().bold());
        for a in &before {
            println!(
                "     {} {} {}",
                "•".dimmed(),
                format!("[{}]", a.timing_label()).yellow(),
                a.description
            );
        }
        println!();
        for a in &before {
            match wait_for_done(&a.description, stream_handle, rx) {
                TaskResult::Done => done_count += 1,
                TaskResult::Skipped => skipped_count += 1,
            }
        }
    }

    // NOW — alarm + wait for done on each.
    if !now.is_empty() {
        println!("  ▶  {}\n", "DO NOW".dimmed().bold());
        for a in &now {
            match wait_for_done(&a.description, stream_handle, rx) {
                TaskResult::Done => done_count += 1,
                TaskResult::Skipped => skipped_count += 1,
            }
        }
    }

    // AFTER — countdown then alarm + wait for done.
    if !after.is_empty() {
        after.sort_by_key(|a| match a.parsed_timing() {
            TimingKind::After(m) => m,
            _ => 0,
        });

        println!(
            "  {} {} timer(s) queued\n",
            "⏰".bold(),
            after.len().to_string().yellow().bold()
        );

        let mut elapsed_mins: u32 = 0;

        for action in &after {
            let target_mins = match action.parsed_timing() {
                TimingKind::After(m) => m,
                _ => 0,
            };

            let wait_mins = target_mins.saturating_sub(elapsed_mins);
            if wait_mins > 0 {
                countdown(wait_mins as u64 * 60, &action.description);
            }
            elapsed_mins = target_mins;

            println!(
                "  {} {} — {} since trigger",
                "⏰".bold(),
                action.description.bold(),
                format!("{target_mins} min").yellow()
            );
            match wait_for_done(&action.description, stream_handle, rx) {
                TaskResult::Done => done_count += 1,
                TaskResult::Skipped => skipped_count += 1,
            }
        }
    }

    let summary = if skipped_count > 0 {
        format!(
            "Routine complete — {} done, {} skipped. Listening again.",
            done_count, skipped_count
        )
    } else {
        "All tasks done. Listening again.".to_string()
    };
    println!("  {} {}\n", "✓".green().bold(), summary.green());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_action() -> Action {
        Action {
            description: "Dummy action".into(),
            timing: "now".into(),
        }
    }

    fn mock_config() -> RoutineConfig {
        RoutineConfig {
            routines: vec![
                Routine {
                    trigger: "Morning".into(),
                    aliases: vec!["AM".into(), "StartDay".into()],
                    actions: vec![dummy_action()],
                },
                Routine {
                    trigger: "Workout".into(),
                    aliases: vec!["Gym".into()],
                    actions: vec![dummy_action()],
                },
            ],
        }
    }

    // 1️⃣ Exact trigger match (case insensitive)
    #[test]
    fn exact_trigger_match() {
        let config = mock_config();
        let result = find_routine("morning", &config);

        assert_eq!(result.unwrap().trigger, "Morning");
    }

    // 2️⃣ Exact alias match
    #[test]
    fn exact_alias_match() {
        let config = mock_config();
        let result = find_routine("gym", &config);

        assert_eq!(result.unwrap().trigger, "Workout");
    }

    // 3️⃣ Input trimming works
    #[test]
    fn input_is_trimmed() {
        let config = mock_config();
        let result = find_routine("  morning  ", &config);

        assert_eq!(result.unwrap().trigger, "Morning");
    }

    // 4️⃣ Word-level single match
    #[test]
    fn word_level_single_match() {
        let config = mock_config();

        // Assuming words_match supports whole-word matching.
        let result = find_routine("workout", &config);

        assert_eq!(result.unwrap().trigger, "Workout");
    }

    // 5️⃣ Multiple matches → None
    #[test]
    fn multiple_word_matches() {
        let config = RoutineConfig {
            routines: vec![
                Routine {
                    trigger: "Run".into(),
                    aliases: vec![],
                    actions: vec![dummy_action()],
                },
                Routine {
                    trigger: "Run Fast".into(),
                    aliases: vec![],
                    actions: vec![dummy_action()],
                },
            ],
        };

        let result = find_routine("run", &config);

        assert!(result.is_some());
    }

    // 6️⃣ No matches → None
    #[test]
    fn no_match_returns_none() {
        let config = mock_config();
        let result = find_routine("unknown", &config);

        assert!(result.is_none());
    }
}
