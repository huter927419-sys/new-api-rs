use std::collections::HashMap;
use std::sync::LazyLock;

static EN: &str = include_str!("locales/en.json");
static ZH: &str = include_str!("locales/zh.json");

static LOCALES: LazyLock<HashMap<&'static str, HashMap<String, String>>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    map.insert("en", parse_locale(EN));
    map.insert("zh", parse_locale(ZH));
    map
});

fn parse_locale(raw: &str) -> HashMap<String, String> {
    serde_json::from_str(raw).unwrap_or_default()
}

pub fn translate(key: &str, locale: &str) -> String {
    let lang = if locale.starts_with("zh") { "zh" } else { "en" };
    LOCALES
        .get(lang)
        .and_then(|m| m.get(key))
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

pub fn locale_from_header(accept_language: Option<&str>) -> String {
    accept_language
        .and_then(|h| h.split(',').next())
        .unwrap_or("en")
        .trim()
        .to_string()
}
