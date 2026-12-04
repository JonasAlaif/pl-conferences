//! `state.json`: what was attempted, what happened, and which maintenance
//! codes are active. Also renders `MAINTENANCE.md` and the README summary.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Ok,
    NotFound,
    FetchFailed,
    Invalid,
    NoVolunteerProgram,
    Abandoned,
    /// A serious error (e.g. the model server unreachable); retried next run.
    Error,
}

/// Maintenance codes. Each marks a degraded-but-working path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Hash)]
pub enum Code {
    /// Primary search backend (DuckDuckGo) returned nothing; a fallback backend was used.
    E001,
    /// All search backends failed; LLM URL guessing was used.
    E002,
    /// Page found only by link-following from a search hit.
    E003,
    /// Headless Chrome was needed to render the page.
    E004,
    /// Extraction needed the corrective retry.
    E005,
    /// Conference-year not found for three or more consecutive runs.
    E006,
    /// llama.cpp or the model was fetched from a fallback source.
    E007,
    /// Primary search backend throttled or blocked the runner; a fallback backend was used.
    E008,
    /// A page could only be fetched by ignoring an invalid TLS certificate.
    E009,
    /// Retired: the Ollama model tag resolved to a different build than the pinned one.
    E010,
    /// The same conference-year ended in an error (a panic or an unexpected failure) in two or more consecutive runs.
    E011,
}

impl Code {
    /// Codes no longer raised: what they marked turned out to be normal
    /// operation. They stay in the enum so older state files and records
    /// still parse, and are left out of every report.
    pub fn retired(self) -> bool {
        matches!(self, Code::E003 | Code::E005 | Code::E010)
    }

    pub fn hint(self) -> &'static str {
        match self {
            Code::E001 => "The primary search backend (DuckDuckGo) returned no results; a fallback backend was used. Check `src/search.rs` selectors if this persists.",
            Code::E002 => "Every search backend failed; the page was found by asking the model to guess URLs. Search parsing in `src/search.rs` probably needs updating.",
            Code::E003 => "Retired: the page was found by following a link, which is normal operation.",
            Code::E004 => "A page needed headless Chrome to render and Chrome was missing or failed, so the page was read unrendered. Check that Chrome is still preinstalled on the runner (`google-chrome --version`) and the flags in `src/fetch.rs`.",
            Code::E005 => "Retired: the corrective retry was needed, which is normal operation.",
            Code::E006 => "No page could be found for this conference-year in three or more consecutive runs. The conference may have moved, been renamed or ended; check `conferences.json`.",
            Code::E007 => "llama.cpp or the model was fetched from a fallback source because this repository's own copy (a release) was missing or did not match its checksums. Re-create it: run the \"Store a model in a release\" workflow for the model, and check the llama.cpp release named in `.github/workflows/scrape.yml`.",
            Code::E008 => "The primary search backend (DuckDuckGo) throttled or blocked the runner (HTTP 429/202/403); a fallback backend was used. Nothing to fix unless it happens every run; then run `pl-conferences search \"<query>\"` on a runner to see what the engine answers, check that `curl` is still installed there (the engine challenges the built-in client), and raise `PLC_SEARCH_GAP`.",
            Code::E009 => "The page's TLS certificate was invalid and was ignored. Check whether the conference site moved; the source URL is in the JSON next to the calendar.",
            Code::E010 => "Retired: the model is now this repository's own checksummed copy, so an upstream change cannot reach a run.",
            Code::E011 => "This conference-year errored (a panic or an unexpected failure, see the note) in two or more consecutive runs; the run continued without it. Reproduce locally with `cargo run -- --conference <name> --year <year> --dry-run`.",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attempt {
    pub last_attempt: DateTime<Utc>,
    pub attempts: u32,
    pub outcome: Outcome,
    #[serde(default)]
    pub consecutive_failures: u32,
    #[serde(default)]
    pub backend: Option<String>,
    #[serde(default)]
    pub codes: Vec<Code>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct State {
    pub last_run: Option<DateTime<Utc>>,
    pub run_count: u64,
    #[serde(default)]
    pub last_run_codes: Vec<Code>,
    /// Keyed by `CONF/TRACK/YEAR/cfp` or `CONF/TRACK/YEAR/volunteer`.
    #[serde(default)]
    pub runs: BTreeMap<String, Attempt>,
}

impl State {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path)?;
        serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self)? + "\n")?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&Attempt> {
        self.runs.get(key)
    }

    /// Fold the states written by parallel workers (each started from the
    /// same base and touched only its own conference) into this one: per
    /// conference-year the most recent attempt wins, the run counter is the
    /// highest seen, the last run is the latest, and the workflow codes are
    /// the union.
    pub fn merge(&mut self, parts: &[State]) {
        for p in parts {
            for (k, a) in &p.runs {
                if self.runs.get(k).is_none_or(|mine| a.last_attempt > mine.last_attempt) {
                    self.runs.insert(k.clone(), a.clone());
                }
            }
            self.run_count = self.run_count.max(p.run_count);
            self.last_run = self.last_run.max(p.last_run);
            self.last_run_codes.extend(p.last_run_codes.iter().copied());
        }
        self.last_run_codes.sort();
        self.last_run_codes.dedup();
    }

    /// Record an attempt. Not-found streaks of three or more raise E006, but
    /// only once the edition is `overdue` (its year has started); a
    /// next-year call for papers that is not out yet is normal.
    pub fn record(&mut self, key: &str, outcome: Outcome, backend: Option<String>, mut codes: Vec<Code>, note: String, now: DateTime<Utc>, overdue: bool) {
        let prev = self.runs.get(key).cloned();
        let attempts = prev.as_ref().map(|a| a.attempts).unwrap_or(0) + 1;
        let failed = !matches!(outcome, Outcome::Ok | Outcome::NoVolunteerProgram | Outcome::Abandoned);
        let consecutive_failures = if failed { prev.as_ref().map(|a| a.consecutive_failures).unwrap_or(0) + 1 } else { 0 };
        if outcome == Outcome::NotFound && consecutive_failures >= 3 && overdue {
            codes.push(Code::E006);
        }
        if outcome == Outcome::Error && prev.as_ref().is_some_and(|a| a.outcome == Outcome::Error) {
            codes.push(Code::E011);
        }
        codes.sort();
        codes.dedup();
        self.runs.insert(key.to_string(), Attempt { last_attempt: now, attempts, outcome, consecutive_failures, backend, codes, note });
    }

    /// Active codes with the keys they apply to, for MAINTENANCE.md.
    pub fn active_codes(&self) -> BTreeMap<Code, Vec<(String, DateTime<Utc>)>> {
        let mut m: BTreeMap<Code, Vec<(String, DateTime<Utc>)>> = BTreeMap::new();
        for (k, a) in &self.runs {
            for c in a.codes.iter().filter(|c| !c.retired()) {
                m.entry(*c).or_default().push((k.clone(), a.last_attempt));
            }
        }
        for c in self.last_run_codes.iter().filter(|c| !c.retired()) {
            m.entry(*c).or_default().push(("(workflow)".into(), self.last_run.unwrap_or_else(Utc::now)));
        }
        m
    }

    pub fn render_maintenance(&self) -> String {
        let mut s = String::from("# Maintenance status\n\n");
        s.push_str("This file is regenerated on every run from `state.json`. Each code marks a fallback path that worked but suggests the primary mechanism needs a look. Codes disappear once the primary path works again.\n\n");
        match self.last_run {
            Some(t) => s.push_str(&format!("Last run: {}\n\n", t.format("%Y-%m-%d %H:%M UTC"))),
            None => s.push_str("Last run: never\n\n"),
        }
        let active = self.active_codes();
        if active.is_empty() {
            s.push_str("No active maintenance codes.\n\n");
        } else {
            for (code, keys) in &active {
                s.push_str(&format!("## {code:?}\n\n{}\n\n", code.hint()));
                for (k, t) in keys {
                    s.push_str(&format!("- `{k}` (last seen {})\n", t.format("%Y-%m-%d")));
                }
                s.push('\n');
            }
        }
        s.push_str("## Recent outcomes\n\n| Conference-year | Outcome | Attempts | Last attempt | Note |\n|---|---|---|---|---|\n");
        // Most recent attempt first.
        let mut recent: Vec<(&String, &Attempt)> = self.runs.iter().collect();
        recent.sort_by(|a, b| b.1.last_attempt.cmp(&a.1.last_attempt).then_with(|| a.0.cmp(b.0)));
        for (k, a) in recent {
            s.push_str(&format!("| `{k}` | {} | {} | {} | {} |\n", format!("{:?}", a.outcome).to_lowercase(), a.attempts, a.last_attempt.format("%Y-%m-%d"), a.note.replace('|', "/")));
        }
        s
    }

    /// One-line summary for the README.
    pub fn summary_line(&self) -> String {
        let active = self.active_codes();
        let last = self.last_run.map(|t| t.format("%Y-%m-%d").to_string()).unwrap_or_else(|| "never".into());
        if active.is_empty() {
            format!("Last run: {last}. No maintenance needed. See [MAINTENANCE.md](MAINTENANCE.md).")
        } else {
            let codes: Vec<String> = active.keys().map(|c| format!("{c:?}")).collect();
            format!("Last run: {last}. **Maintenance codes active: {}** - see [MAINTENANCE.md](MAINTENANCE.md).", codes.join(", "))
        }
    }
}

/// Replace the text between `<!-- name:start -->` and `<!-- name:end -->`.
pub fn replace_marked(text: &str, name: &str, body: &str) -> String {
    let start = format!("<!-- {name}:start -->");
    let end = format!("<!-- {name}:end -->");
    match (text.find(&start), text.find(&end)) {
        (Some(a), Some(b)) if a < b => format!("{}{start}\n{body}\n{}", &text[..a], &text[b..]),
        _ => format!("{text}\n{start}\n{body}\n{end}\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_found_streak_raises_e006() {
        let mut st = State::default();
        let now = Utc::now();
        for _ in 0..2 {
            st.record("X/X/2027/cfp", Outcome::NotFound, None, vec![], String::new(), now, true);
        }
        assert!(st.get("X/X/2027/cfp").unwrap().codes.is_empty());
        st.record("X/X/2027/cfp", Outcome::NotFound, None, vec![], String::new(), now, false);
        assert!(st.get("X/X/2027/cfp").unwrap().codes.is_empty(), "not overdue: no E006");
        st.record("X/X/2027/cfp", Outcome::NotFound, None, vec![], String::new(), now, true);
        assert_eq!(st.get("X/X/2027/cfp").unwrap().codes, vec![Code::E006]);
        st.record("X/X/2027/cfp", Outcome::Ok, Some("brave".into()), vec![Code::E003, Code::E009], String::new(), now, true);
        let a = st.get("X/X/2027/cfp").unwrap();
        assert_eq!(a.consecutive_failures, 0);
        assert_eq!(a.codes, vec![Code::E003, Code::E009]);
        assert!(st.render_maintenance().contains("## E009"));
        assert!(st.summary_line().contains("E009"));
        // Retired codes in older state are never reported.
        assert!(!st.render_maintenance().contains("## E003") && !st.summary_line().contains("E003"));
        // Repeated errors on one conference-year surface as E011.
        st.record("Y/Y/2027/cfp", Outcome::Error, None, vec![], "panic: x".into(), now, true);
        assert!(st.get("Y/Y/2027/cfp").unwrap().codes.is_empty());
        st.record("Y/Y/2027/cfp", Outcome::Error, None, vec![], "panic: x".into(), now, true);
        assert_eq!(st.get("Y/Y/2027/cfp").unwrap().codes, vec![Code::E011]);
    }

    #[test]
    fn merge_takes_the_newest_attempt_per_key() {
        let t0 = Utc::now() - chrono::Duration::hours(2);
        let t1 = Utc::now() - chrono::Duration::hours(1);
        let t2 = Utc::now();
        let mut base = State::default();
        base.run_count = 4;
        base.record("A/A/2027/cfp", Outcome::NotFound, None, vec![], "old".into(), t0, false);
        base.record("B/B/2027/cfp", Outcome::Ok, None, vec![], "base".into(), t0, false);
        // Worker for A: newer attempt on A, stale copy of B from the same base.
        let mut wa = base.clone();
        wa.record("A/A/2027/cfp", Outcome::Ok, Some("ddg-html".into()), vec![Code::E003], "new".into(), t2, false);
        wa.run_count = 5;
        wa.last_run = Some(t2);
        wa.last_run_codes = vec![Code::E007];
        // Worker for B: attempted B again.
        let mut wb = base.clone();
        wb.record("B/B/2027/cfp", Outcome::Ok, None, vec![], "worker b".into(), t1, false);
        wb.run_count = 5;
        wb.last_run = Some(t1);
        base.merge(&[wb, wa]);
        assert_eq!(base.get("A/A/2027/cfp").unwrap().note, "new");
        assert_eq!(base.get("A/A/2027/cfp").unwrap().codes, vec![Code::E003]);
        assert_eq!(base.get("B/B/2027/cfp").unwrap().note, "worker b", "a worker's stale copy of another conference never wins");
        assert_eq!(base.run_count, 5);
        assert_eq!(base.last_run, Some(t2));
        assert_eq!(base.last_run_codes, vec![Code::E007]);
    }

    #[test]
    fn marked_replacement() {
        let t = "# Title\n<!-- x:start -->\nold\n<!-- x:end -->\ntail";
        assert_eq!(replace_marked(t, "x", "new"), "# Title\n<!-- x:start -->\nnew\n<!-- x:end -->\ntail");
        assert!(replace_marked("plain", "x", "new").contains("<!-- x:start -->\nnew\n<!-- x:end -->"));
    }
}
