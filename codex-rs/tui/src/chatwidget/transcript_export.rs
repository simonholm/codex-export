//! Default destination helpers for on-demand transcript exports.

use super::*;

impl ChatWidget {
    pub(super) fn default_transcript_export_path(&self) -> PathBuf {
        let filename = self.thread_id().map_or_else(
            || "codex-session.md".to_string(),
            |thread_id| format!("codex-session-{thread_id}.md"),
        );
        PathBuf::from(filename)
    }
}
