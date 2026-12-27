//! Task 161: `docs/src/intermediate/settings.md` names only real
//! `OrbokSettings` keys. Review 340 §2.2 found the page documenting six
//! keys that do not exist (`index.quality_mode`, `search.default_mode`,
//! `search.rerank_default`, `storage.cache_limit_bytes`,
//! `privacy.search_history_retention`, `ui.locale`) -- a reader who
//! edited the file from that page wrote keys orbok silently ignored.
//!
//! This gate reads the page itself (not a copy) and checks every
//! backtick-quoted key in a "Setting" table's first column against
//! `serde_json::to_value(OrbokSettings::default())`'s real field names,
//! both directions: a documented key that is not a real field fails,
//! and a real field that is neither documented nor on
//! [`DELIBERATELY_UNDOCUMENTED`] fails too.
//!
//! Deliberately not a doctest or a build script: a markdown table is
//! not something `rustdoc` or a derive macro can check, and this needs
//! to run on every `cargo test`, not only when someone remembers to
//! look.

/// Fields present in `OrbokSettings`'s own JSON that the settings
/// reference page leaves out on purpose, with why. Empty today -- every
/// real field has a documented row -- kept as a named mechanism so a
/// genuinely internal field added later has somewhere to go besides
/// silently failing this gate.
#[allow(dead_code)]
const DELIBERATELY_UNDOCUMENTED: &[(&str, &str)] = &[];

const SETTINGS_DOC: &str = include_str!("../../../docs/src/intermediate/settings.md");

/// Every backtick-quoted key in a "Setting"-headed table's first column,
/// across the whole page. Deliberately excludes any other table (the
/// Appearance section's own "Your system | orbok uses" table, and the
/// "Environment variables" table at the bottom both have backtick-quoted
/// first cells too, but neither is a settings-key table).
fn documented_setting_keys(markdown: &str) -> Vec<String> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut keys = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let is_settings_header = first_cell(lines[i]).as_deref() == Some("Setting");
        let next_is_separator = lines.get(i + 1).is_some_and(|l| is_separator_row(l.trim()));
        if is_settings_header && next_is_separator {
            let mut j = i + 2;
            while let Some(line) = lines.get(j) {
                let trimmed = line.trim();
                if !trimmed.starts_with('|') {
                    break;
                }
                if let Some(cell) = first_cell(line)
                    && let Some(key) = backtick_quoted(&cell)
                {
                    keys.push(key);
                }
                j += 1;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    keys
}

fn first_cell(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if !trimmed.starts_with('|') {
        return None;
    }
    trimmed
        .split('|')
        .nth(1)
        .map(|cell| cell.trim().to_string())
}

fn is_separator_row(trimmed: &str) -> bool {
    trimmed.starts_with('|') && trimmed.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// `cell` is exactly one backtick-quoted key (`` `theme` ``, not
/// `` `foo` and `bar` `` or plain prose) -- the single shape every real
/// row in this page's settings tables uses.
fn backtick_quoted(cell: &str) -> Option<String> {
    let inner = cell.strip_prefix('`')?.strip_suffix('`')?;
    if inner.is_empty() || inner.contains('`') {
        return None;
    }
    Some(inner.to_string())
}

fn real_setting_keys() -> Vec<String> {
    let value = serde_json::to_value(crate::settings::OrbokSettings::default())
        .expect("OrbokSettings always serializes");
    value
        .as_object()
        .expect("OrbokSettings serializes as a JSON object")
        .keys()
        .cloned()
        .collect()
}

fn check(markdown: &str, real_keys: &[String]) {
    let documented = documented_setting_keys(markdown);

    for key in &documented {
        assert!(
            real_keys.iter().any(|real| real == key),
            "docs/src/intermediate/settings.md documents `{key}`, which is not a field of \
             OrbokSettings -- either it was renamed/removed in the code and the page is stale, \
             or it never existed and should be found elsewhere (a database setting, a CLI flag) \
             or removed, per Task 161"
        );
    }

    for real in real_keys {
        let is_documented = documented.iter().any(|d| d == real);
        let is_allowed = DELIBERATELY_UNDOCUMENTED.iter().any(|(k, _)| k == real);
        assert!(
            is_documented || is_allowed,
            "OrbokSettings has a field `{real}` that docs/src/intermediate/settings.md does not \
             document and that is not on DELIBERATELY_UNDOCUMENTED -- add a row for it, or add it \
             to DELIBERATELY_UNDOCUMENTED with why it is left out"
        );
    }
}

#[test]
fn settings_reference_names_only_real_keys() {
    check(SETTINGS_DOC, &real_setting_keys());
}

#[test]
fn documented_setting_keys_ignores_other_tables() {
    // The "Your system | orbok uses" table and the "Environment
    // variables" table both have backtick-quoted first cells
    // (`ORBOK_DATA_DIR` etc.) but are not settings-key tables.
    let keys = documented_setting_keys(SETTINGS_DOC);
    assert!(!keys.iter().any(|k| k == "ORBOK_DATA_DIR"));
    assert!(!keys.iter().any(|k| k == "ORBOK_THEME"));
    assert!(!keys.iter().any(|k| k == "RUST_LOG"));
}
