use serde::de::DeserializeOwned;

/// Decodes newline-delimited JSON (NDJSON) defensively, skipping blank or malformed lines.
pub fn decode_json_lines<T: DeserializeOwned>(output: &str) -> Vec<T> {
    let mut results = Vec::new();
    for (index, raw_line) in output.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<T>(line) {
            Ok(decoded) => results.push(decoded),
            Err(err) => {
                tracing::warn!(
                    "Skipping malformed JSON line {} for {}: {}",
                    index + 1,
                    std::any::type_name::<T>(),
                    err
                );
            }
        }
    }
    results
}
