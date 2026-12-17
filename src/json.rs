//! Minimal field extraction from a flat JSON object (stdlib only).
//! Enough for {"query":"...","biome":"...","x":30,"y":40} request bodies.

pub fn get_string(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let start = body.find(&pat)? + pat.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn get_number(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let start = body.find(&pat)? + pat.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | 'e' | 'E' | '+'))
        .collect();
    num.parse::<f64>().ok()
}
