/// Limpia espacios invisibles de páginas web y saltos de línea excesivos,
/// manteniendo el texto legible y libre de estilos/fondos HTML.
pub fn clean_text(raw: &str) -> String {
    let normalized = raw.replace('\u{00A0}', " ").replace("\r\n", "\n");

    let mut result_lines: Vec<&str> = Vec::new();
    let mut empty_streak = 0;

    for line in normalized.lines() {
        let trimmed_right = line.trim_end();
        if trimmed_right.trim().is_empty() {
            empty_streak += 1;
            if empty_streak <= 1 {
                result_lines.push("");
            }
        } else {
            empty_streak = 0;
            result_lines.push(trimmed_right);
        }
    }

    result_lines.join("\n").trim().to_string()
}