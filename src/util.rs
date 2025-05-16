use regex::Regex;

pub fn to_snake_case(input: &str) -> String {
    let mut snake_case = String::new();
    for (i, c) in input.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            snake_case.push('_');
        }
        snake_case.push(c.to_ascii_lowercase());
    }
    snake_case
}

pub fn to_pascal_case(input: &str) -> String {
    input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map(|c| c.to_ascii_uppercase()).unwrap_or_default().to_string()
                + &chars.as_str().to_ascii_lowercase()
        })
        .collect()
}

/// A set of reserved Rust keywords (and some future keywords).
/// We compare in lowercase, so everything is all-lowercase here.
static RUST_KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "abstract", "async", "await", "become", "box", "do", "final", "macro", "override",
    "priv", "try", "typeof", "unsized", "virtual", "yield",
];

pub fn remove_generic_parameters(name: &str) -> String {
    let re = Regex::new(r"<.*>").unwrap();
    re.replace_all(name, "").to_string()
}

/// Naively sanitize a field name by:
/// 1) If it begins with '@', replace that '@' with 'at_'.
/// 2) Replace non-alphanumeric characters with '_'.
/// 3) Convert to lowercase.
/// 4) Prefix with '_' if it starts with a digit.
/// 5) Prefix with '_' if it's a Rust keyword.
///
/// e.g. `@type` => `at_type`, then => `at_type` => `_type` if it's a keyword;
/// or `@some-other` => `at_some-other` => `at_some_other`.
pub fn sanitize_field_name(name: &str) -> String {
    // 1) If it begins with '@', replace that '@' with 'at_'.
    let name = if name.starts_with('@') {
        // Strip off the '@', prepend `at_`.
        format!("at_{}", &name[1..])
    } else {
        // Otherwise just use the original name.
        name.to_owned()
    };

    // 2) Replace all non-alphanumeric characters with '_'.
    let re = Regex::new(r"[^A-Za-z0-9_]+").unwrap();
    let mut sanitized = re.replace_all(&name, "_").to_string();

    // 3) Convert everything to lowercase for typical Rust style.
    sanitized = to_snake_case(&sanitized);

    // 4) If it starts with a digit, prepend an underscore.
    if sanitized
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
    {
        sanitized.insert(0, '_');
    }

    // 5) If it's a known Rust keyword, prepend an underscore.
    if RUST_KEYWORDS.contains(&sanitized.as_str()) {
        sanitized.insert(0, '#');
        sanitized.insert(0, 'r');
    }

    sanitized
}

pub fn add_header( str: String ) -> String {
    format!("// Auto-generated. Do not modify.\n\n{}", str)
}