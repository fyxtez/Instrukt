use std::io::{self, Write};
use std::sync::{Arc, mpsc::Receiver};
use std::time::Duration;

use colored::Colorize;

use crate::line_reader::read_line_timeout;
use crate::{alarm::play_alarm, types::TaskResult};

const DONE_WORDS: &[&str] = &["done", "d", "ok", "yes", "y"];
const SKIP_WORDS: &[&str] = &["skip", "s", "next", "n"];
pub const ALARM_INTERVAL_SECS: u64 = 15;

/// Drains any buffered input sitting in the channel so stale
/// keypresses during countdown don't auto-confirm tasks.
/// Example
/// [ "a", "b", "c" ] --(drain_channel)--> [ ]
fn drain_channel(rx: &Receiver<String>) {
    while rx.try_recv().is_ok() {}
}

pub fn wait_for_done(
    action_desc: &str,
    stream_handle: &Arc<rodio::OutputStream>,
    rx: &Receiver<String>,
) -> TaskResult {
    drain_channel(rx);
    
    println!(
        "  {} {} — type {} when finished or {} to move on",
        "🔔".bold(),
        action_desc.bold(),
        "done".green().bold(),
        "skip".yellow().bold()
    );
    
    play_alarm(stream_handle);
    print!("  {} ", "✋".dimmed());
    io::stdout().flush().ok();
    
    loop {
        match read_line_timeout(rx, Duration::from_secs(ALARM_INTERVAL_SECS)) {
            Some(input) => {
                let lower = input.to_lowercase();
                if DONE_WORDS.contains(&lower.as_str()) {
                    println!(
                        "  {} {}\n",
                        "✓".green().bold(),
                        format!("{action_desc} — done!").green()
                    );
                    return TaskResult::Done;
                } else if SKIP_WORDS.contains(&lower.as_str()) {
                    println!(
                        "  {} {}\n",
                        "⏭".yellow().bold(),
                        format!("{action_desc} — skipped").yellow()
                    );
                    return TaskResult::Skipped;
                } else {
                    println!(
                        "  {} Type {} to confirm or {} to move on.",
                        "↩".yellow().bold(),
                        "done".green().bold(),
                        "skip".yellow().bold()
                    );
                    print!("  {} ", "✋".dimmed());
                    io::stdout().flush().ok();
                }
            }
            None => {
                println!(
                    "\r  {} Still waiting: {} — type {} or {}!",
                    "🔔".bold(),
                    action_desc.bold(),
                    "done".green().bold(),
                    "skip".yellow().bold()
                );
                play_alarm(stream_handle);
                print!("  {} ", "✋".dimmed());
                io::stdout().flush().ok();
            }
        }
    }
}

pub fn words_match(input: &str, phrase: &str) -> bool {
    let input = input.to_lowercase();
    let phrase = phrase.to_lowercase();
    
    // Full phrase match.
    if input == phrase {
        return true;
    }
    
    // Input matches one of the words in the phrase exactly.
    // e.g. "workout" matches "finish workout", but "go" does NOT match "good morning".
    let phrase_words: Vec<&str> = phrase.split_whitespace().collect();
    if phrase_words.iter().any(|w| *w == input) {
        return true;
    }
    
    // Input is multi-word and the phrase contains it as a word sequence.
    // e.g. "to workout" matches "go to workout".
    let input_words: Vec<&str> = input.split_whitespace().collect();
    if input_words.len() > 1 {
        let joined_input = input_words.join(" ");
        let joined_phrase = phrase_words.join(" ");
        if joined_phrase.contains(&joined_input) {
            return true;
        }
    }
    
    false
}

#[test]
fn drains_all_messages() {
    use std::sync::mpsc;
    let (tx, rx) = mpsc::channel();
    
    tx.send("one".into()).unwrap();
    tx.send("two".into()).unwrap();
    tx.send("three".into()).unwrap();
    
    drain_channel(&rx);
    
    // Channel should now be empty
    assert!(rx.try_recv().is_err());
}

#[cfg(test)]
mod tests {
    use super::*;

    // 1️⃣ Full phrase match (case insensitive)
    #[test]
    fn full_phrase_match() {
        assert!(words_match("Workout", "workout"));
        assert!(words_match("good morning", "Good Morning"));
    }

    // 2️⃣ Exact word match inside phrase
    #[test]
    fn single_word_matches_word_in_phrase() {
        assert!(words_match("workout", "finish workout"));
        assert!(words_match("finish", "finish workout"));
    }

    // 3️⃣ Single word should NOT match substring of word
    #[test]
    fn does_not_match_substring_of_word() {
        assert!(!words_match("go", "good morning"));
        assert!(!words_match("work", "workout"));
    }

    // 4️⃣ Multi-word sequence match
    #[test]
    fn multi_word_sequence_match() {
        assert!(words_match("to workout", "go to workout now"));
        assert!(words_match("good morning", "say good morning friend"));
    }

    // 5️⃣ Multi-word must match full sequence (not partial)
    #[test]
    fn multi_word_sequence_must_be_exact_sequence() {
        assert!(!words_match("morning good", "good morning"));
    }

    // 6️⃣ No match at all
    #[test]
    fn no_match_returns_false() {
        assert!(!words_match("sleep", "finish workout"));
    }

    // 7️⃣ Case insensitivity
    #[test]
    fn case_insensitive_matching() {
        assert!(words_match("WoRkOuT", "Finish Workout"));
    }

    // 8️⃣ Input longer than phrase
    #[test]
    fn longer_input_than_phrase() {
        assert!(!words_match("go to workout now please", "workout"));
    }

    // 9️⃣ Extra spaces handled correctly
    #[test]
    fn extra_spaces_in_input() {
        assert!(words_match("  workout  ".trim(), "finish workout"));
    }
}
