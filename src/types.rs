use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct RoutineConfig {
    pub routines: Vec<Routine>,
}

#[derive(Debug, PartialEq)]
pub enum TaskResult {
    Done,
    Skipped,
}

#[derive(Debug, Deserialize)]
pub struct Routine {
    pub trigger: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub actions: Vec<Action>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Action {
    pub description: String,
    /// "now", "30 before", "15 after"
    pub timing: String,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum TimingKind {
    Before(u32),
    Now,
    After(u32),
}

impl Action {
    pub fn parsed_timing(&self) -> TimingKind {
        let s = self.timing.trim().to_lowercase();
        if s == "now" {
            return TimingKind::Now;
        }
        let parts: Vec<&str> = s.split_whitespace().collect();
        if let [mins_str, kind] = parts.as_slice()
            && let Ok(mins) = mins_str.parse::<u32>()
        {
            return match *kind {
                "before" | "b" => TimingKind::Before(mins),
                "after" | "a" => TimingKind::After(mins),
                _ => TimingKind::Now,
            };
        }
        TimingKind::Now
    }

    pub fn timing_label(&self) -> String {
        match self.parsed_timing() {
            TimingKind::Before(m) => format!("{m} min before"),
            TimingKind::Now => "now".into(),
            TimingKind::After(m) => format!("{m} min after"),
        }
    }
}
