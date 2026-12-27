//! Local, bounded observations. No transport, filesystem or user input in event fields.
use crate::{Studio, renderer_diagnostics, workspace};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::time::Instant;

const LIMIT: usize = 16;

#[derive(Default)]
pub(crate) struct Diagnostics {
    pub expanded: bool,
    pub capturing: bool,
    saved: Option<u64>,
    sequence: u64,
    events: VecDeque<Value>,
    dropped: u64,
}

impl Diagnostics {
    pub fn toggle(&mut self) {
        if !self.capturing {
            self.events.clear();
            self.dropped = 0;
        }
        self.capturing = !self.capturing;
    }

    pub fn record(&mut self, operation: &'static str, result: &'static str, start: Instant) {
        if !self.capturing {
            return;
        }
        self.sequence = self.sequence.saturating_add(1);
        if self.events.len() == LIMIT {
            self.events.pop_front();
            self.dropped += 1;
        }
        self.events.push_back(json!({
            "sequence":self.sequence,"operation":operation,"result":result,
            "elapsedMicros":start.elapsed().as_micros().min(u64::MAX as u128) as u64
        }));
    }

    pub fn save(&mut self, revision: Option<u64>, start: Instant) {
        if let Some(revision) = revision {
            self.saved = Some(revision)
        }
        self.record(
            "save",
            if revision.is_some() {
                "saved"
            } else {
                "failed"
            },
            start,
        );
    }
}

// Hash only the running binary, once per process on the first explicit inspection.
fn executable_checksum() -> Option<&'static str> {
    static DIGEST: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    DIGEST
        .get_or_init(|| {
            let file = std::fs::File::open(std::env::current_exe().ok()?).ok()?;
            let mut hash = blake3::Hasher::new();
            hash.update_reader(file).ok()?;
            Some(hash.finalize().to_hex().to_string())
        })
        .as_deref()
}

pub(crate) fn bundle(s: &Studio) -> Value {
    let d = &s.diagnostics;
    let mode = s.agent.mode();
    let operations = mode.map(workspace::operations).unwrap_or_default();
    json!({
        "format":"prints-diagnostics/1",
        "executableBlake3":executable_checksum(),
        "release":env!("CARGO_PKG_VERSION"),
        "source":option_env!("PRINTS_SOURCE_REVISION").filter(|r|r.len()==40 && r.bytes().all(|b|b.is_ascii_hexdigit())),
        "os":std::env::consts::OS,"arch":std::env::consts::ARCH,
        "renderer":renderer_diagnostics::observe(),
        "workspaceRevision":s.revision().to_string(),
        "revisionAtLastSuccessfulSave":d.saved.map(|r|r.to_string()),
        "saveStatus":s.working.status(),
        "access":mode,"permittedOperations":operations,"supportedOperations":workspace::OPERATIONS,
        "connection":s.hosted.report(),
        "capture":{"active":d.capturing,"limit":LIMIT,"dropped":d.dropped,"events":d.events},
        "limits":"This session only. A save records the workspace revision at that instant. Selection and navigation may change it without changing the saved draft."
    })
}

pub(crate) fn command(s: &mut Studio, input: Value) -> Value {
    let op = input
        .pointer("/request/op")
        .and_then(Value::as_str)
        .and_then(|key| {
            workspace::OPERATIONS
                .iter()
                .copied()
                .find(|name| *name == key)
        })
        .unwrap_or("invalid");
    let start = Instant::now();
    let reply = workspace::evaluate_value(s, input);
    let result = match reply["kind"].as_str() {
        Some("ok") => "ok",
        Some("no_change") => "no_change",
        Some("denied") => "denied",
        Some("conflict") => "conflict",
        Some("duplicate") => "duplicate",
        _ => "invalid",
    };
    if op != "diagnostics" || result != "ok" {
        s.diagnostics.record(op, result, start)
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_is_deliberate_finite_and_a_failed_save_keeps_the_last_success() {
        let mut d = Diagnostics::default();
        d.save(Some(10), Instant::now());
        assert!(d.events.is_empty());
        d.toggle();
        for _ in 0..18 {
            d.save(None, Instant::now());
        }
        assert_eq!(d.events.len(), 16);
        assert_eq!(d.dropped, 2);
        assert_eq!(d.saved, Some(10));
        d.toggle();
        d.record("read", "ok", Instant::now());
        assert_eq!(d.events.back().unwrap()["sequence"], 18);
        d.toggle();
        assert!(d.events.is_empty());
        assert_eq!(d.dropped, 0);
    }
}

#[cfg(test)]
mod permissions {
    use super::*;
    use crate::workspace::AccessMode;
    #[test]
    fn fixture_reads_match_the_panel_and_end_on_revocation() {
        let mut s = Studio::with_preferences(rune::prefs::Prefs::memory(), true);
        s.draft.text = "PRIVATE TEXT".into();
        s.agent.activate(AccessMode::Read).unwrap();
        let bearer = s.agent.bearer().unwrap().to_owned();
        let request = json!({"request":{"op":"diagnostics"},"id":"proof","workspace":s.agent.workspace(),"bearer":bearer});
        s.diagnostics.toggle();
        let reply = command(&mut s, request.clone());
        let report = &reply["result"]["bundle"];
        assert_eq!(report, &bundle(&s));
        assert_eq!(report["workspaceRevision"], reply["revision"]);
        assert_eq!(report["capture"]["events"], json!([]));
        for sensitive in [bearer.as_str(), "PRIVATE TEXT", "/Users/", "/home/"] {
            assert!(!report.to_string().contains(sensitive));
        }
        let mut edit = request.clone();
        edit["request"] =
            json!({"op":"edit_brief","text":"no","expected_revision":reply["revision"]});
        assert_eq!(command(&mut s, edit)["kind"], "denied");
        assert_eq!(s.draft.text, "PRIVATE TEXT");
        s.agent.revoke();
        assert_eq!(command(&mut s, request)["kind"], "denied");
        assert_eq!(s.diagnostics.events.len(), 2);
    }
}
