//! Observe the device used by the Prints window without creating a diagnostic GPU.
use rune::{Compositor, Frame, compose::DeviceKey};
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const PIN: &str = "e725e066548688ad1bb1f38ce64ae73f06ec0968";
const DEFAULT: &str = if cfg!(target_os = "macos") {
    "metal"
} else {
    "wgpu"
};

#[derive(Clone, Copy)]
struct Observation {
    requested: &'static str,
    actual: &'static str,
    reason: &'static str,
    time_ms: Option<u64>,
}

// The main window owns this observation. Its local workspace reader may run on another thread.
static LAST: Mutex<Option<Observation>> = Mutex::new(None);

#[derive(Default)]
pub(crate) struct Observer {
    device: Option<DeviceKey>,
}

impl<S: 'static> Compositor<S> for Observer {
    fn render(&mut self, frame: &mut Frame<'_, S>) {
        let key = frame.device_key();
        if self.device != Some(key) {
            let value = classify(
                &rune::describe_gpu(frame.device),
                std::env::var("RUNE_GPU_BACKEND").ok().as_deref(),
            );
            *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(value);
            self.device = Some(key);
        }
        frame.draw_ui();
    }

    fn draws_own(&self) -> bool {
        false
    }

    fn release_gpu(&mut self) {
        self.clear();
    }
}

impl Observer {
    fn clear(&mut self) {
        if self.device.take().is_some() {
            *LAST.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.clear();
    }
}

// Rune's describe_gpu includes the adapter name. Retain only categories from this pin's
// crates/rune-gpu/src/backend.rs. An unfamiliar description must stay unknown.
fn classify(description: &str, preference: Option<&str>) -> Observation {
    let requested = match preference {
        Some("metal") => "metal",
        Some("wgpu") => "wgpu",
        _ => "default",
    };
    let actual = match description.split_once(" on ").map(|(head, _)| head) {
        Some("Rune's Metal backend") => "rune-metal",
        Some("wgpu Metal") => "wgpu-metal",
        Some("wgpu Vulkan") => "wgpu-vulkan",
        Some("wgpu Dx12") => "wgpu-dx12",
        Some("wgpu Gl") => "wgpu-gl",
        Some("wgpu BrowserWebGpu") => "wgpu-browser",
        Some("wgpu Noop") => "wgpu-noop",
        _ => "unknown",
    };
    let reason = if actual == "unknown" {
        "unknown"
    } else if description.ends_with(" (the default)")
        || description.ends_with(" (the default here)")
    {
        "default"
    } else if (requested == "wgpu" && description.ends_with(" (RUNE_GPU_BACKEND=wgpu)"))
        || (requested == "metal" && description.ends_with(" (RUNE_GPU_BACKEND=metal)"))
    {
        "explicit override"
    } else if description.ends_with(" (App::gpu_backend chose it)") {
        "app preference"
    } else if description.ends_with(" (Rune's Metal backend needs macOS 13 or iOS 16)")
        || description.ends_with(", which Rune's Metal backend lacks)")
        || description.ends_with(" (Rune's metal-backend feature is off)")
    {
        "unsupported capability"
    } else {
        "unknown"
    };
    Observation {
        requested,
        actual,
        reason,
        time_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|duration| duration.as_millis().try_into().ok()),
    }
}

pub(crate) fn observe() -> Value {
    report(*LAST.lock().unwrap_or_else(|e| e.into_inner()))
}

fn report(value: Option<Observation>) -> Value {
    json!({
        "pin": PIN,
        "features": ["metal-backend", "native-file-dialog", "tooling"],
        "platform": std::env::consts::OS,
        "default": DEFAULT,
        "requested": value.map_or("unknown", |v| v.requested),
        "actual": value.map_or("unknown", |v| v.actual),
        "reason": value.map_or("unknown", |v| v.reason),
        "source": if value.is_some() { "rune::describe_gpu" } else { "unavailable" },
        "observedAtUnixMs": value.and_then(|v| v.time_ms),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_and_explicit_override_are_distinct_without_device_names() {
        let normal = classify("Rune's Metal backend on Private GPU (the default)", None);
        assert_eq!((normal.actual, normal.reason), ("rune-metal", "default"));
        let selected = classify(
            "wgpu Metal on Private GPU (RUNE_GPU_BACKEND=wgpu)",
            Some("wgpu"),
        );
        assert_eq!(
            (selected.actual, selected.reason),
            ("wgpu-metal", "explicit override")
        );
        assert!(!report(Some(selected)).to_string().contains("Private"));
    }

    #[test]
    fn unknowns_do_not_assert_fallback_or_expose_input() {
        let unsupported = classify(
            "wgpu Metal on Private GPU (a compositor wants XYZ, which Rune's Metal backend lacks)",
            None,
        );
        assert_eq!(unsupported.reason, "unsupported capability");
        let mystery = classify("wgpu Metal on Private GPU", Some("private setting"));
        assert_eq!((mystery.actual, mystery.reason), ("wgpu-metal", "unknown"));
        assert!(
            !report(Some(mystery))
                .to_string()
                .to_lowercase()
                .contains("private")
        );
        let future = classify("Future backend on Private GPU (the default)", None);
        assert_eq!((future.actual, future.reason), ("unknown", "unknown"));
        assert_eq!(report(None)["actual"], "unknown");
        assert!(report(None)["observedAtUnixMs"].is_null());
    }

    #[test]
    fn report_pin_matches_dependency() {
        let manifest = include_str!("../Cargo.toml");
        let rune = manifest
            .lines()
            .find(|line| line.starts_with("rune = "))
            .unwrap();
        assert!(rune.contains(PIN));
        assert!(!rune.contains("default-features = false"));
        assert!(rune.contains("native-file-dialog") && rune.contains("tooling"));
    }
}
