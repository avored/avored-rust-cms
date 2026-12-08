use chrono::DateTime;

/// Formats an RFC3339 timestamp string into a short readable date (e.g. `Dec 6, 2026`).
///
/// Returns `"-"` for empty values and falls back to the original string if parsing fails.
pub fn format_date(value: &str) -> String {
    if value.is_empty() {
        return "-".to_string();
    }

    DateTime::parse_from_rfc3339(value)
        .map(|date| date.format("%b %-d, %Y").to_string())
        .unwrap_or_else(|_| value.to_string())
}

/// Converts an optional text field into `Some(trimmed)` if non-empty, or `None`.
#[cfg(target_arch = "wasm32")]
pub fn normalize_optional_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
