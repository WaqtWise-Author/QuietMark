//! Local evidence for failures that require the Windows WebView to reproduce.
use dioxus::prelude::*;
use std::io::Write;
use std::path::Path;

const MAX_LOG_BYTES: u64 = 256 * 1024;
const MAX_REPORT_BYTES: usize = 12 * 1024;

pub(super) fn use_preferences_diagnostics() {
    use_future(|| async {
        let mut channel = document::eval(include_str!("diagnostics.js"));
        while let Ok(report) = channel.recv::<serde_json::Value>().await {
            let record = serde_json::json!({
                "timeMs": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),
                "version": option_env!("QUIETMARK_BUILD_VERSION").unwrap_or("development"),
                "report": report,
            });
            let Ok(line) = serde_json::to_vec(&record) else {
                continue;
            };
            if line.len() > MAX_REPORT_BYTES {
                continue;
            }
            let path =
                crate::config::Config::path().with_file_name("preferences-diagnostics.jsonl");
            // Small bounded records; filesystem work must not block WebView events.
            let result = tokio::task::spawn_blocking(move || append_record(&path, &line)).await;
            if !matches!(result, Ok(Ok(()))) {
                tracing::debug!("Could not write preferences diagnostics: {result:?}");
            }
        }
    });
}

fn append_record(path: &Path, line: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let truncate =
        std::fs::metadata(path).is_ok_and(|m| m.len() + line.len() as u64 + 1 > MAX_LOG_BYTES);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(!truncate)
        .truncate(truncate)
        .open(path)?;
    file.write_all(line)?;
    file.write_all(b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_append_and_an_oversized_log_starts_with_the_latest_report() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("prefs/log.jsonl");
        append_record(&path, br#"{"event":"mount"}"#).unwrap();
        append_record(&path, br#"{"event":"edit"}"#).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 2);
        std::fs::write(&path, vec![b' '; MAX_LOG_BYTES as usize]).unwrap();
        append_record(&path, br#"{"event":"error"}"#).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\"event\":\"error\"}\n"
        );
    }
}
