//! The app's settings file as text in and text out. No error quotes it: it may hold keys.

use std::path::Path;

use serde_json::{Map, Value, json};

/// The name of our server in the app.
pub const NAME: &str = "orrery-ping";
const SERVERS: &str = "mcpServers";

/// What the app needs to start the server.
pub fn entry(program: &Path, log: &Path) -> Value {
    json!({"command": program, "args": ["serve", log]})
}

/// The settings with our server added, or None if it is there already.
pub fn with_server(text: &str, entry: &Value) -> Result<Option<String>, String> {
    let mut settings = parse(text)?;
    if has(&settings, entry)? {
        return Ok(None);
    }
    let servers = settings.entry(SERVERS).or_insert_with(|| json!({}));
    if let Some(servers) = servers.as_object_mut() {
        servers.insert(NAME.to_owned(), entry.clone());
    }
    print(&settings).map(Some)
}

/// The settings without our server, or None if it isn't there.
pub fn without_server(text: &str, entry: &Value) -> Result<Option<String>, String> {
    let mut settings = parse(text)?;
    if !has(&settings, entry)? {
        return Ok(None);
    }
    if let Some(servers) = settings.get_mut(SERVERS).and_then(Value::as_object_mut) {
        // Not remove, which moves the last server into the gap.
        servers.shift_remove(NAME);
    }
    print(&settings).map(Some)
}

pub fn has_server(text: &str, entry: &Value) -> Result<bool, String> {
    has(&parse(text)?, entry)
}

/// Whether these settings still name everything that the others do, each server too.
pub fn holds(text: &str, others: &str) -> Result<bool, String> {
    let (settings, others) = (parse(text)?, parse(others)?);
    let server = |settings: &Map<String, Value>, name: &str| {
        settings
            .get(SERVERS)
            .is_some_and(|all| all.get(name).is_some())
    };
    let mut servers = others
        .get(SERVERS)
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(Map::keys);
    Ok(others.keys().all(|key| settings.contains_key(key))
        && servers.all(|name| server(&settings, name)))
}

fn has(settings: &Map<String, Value>, entry: &Value) -> Result<bool, String> {
    let Some(servers) = settings.get(SERVERS) else {
        return Ok(false);
    };
    let servers = servers
        .as_object()
        .ok_or(format!("its {SERVERS} is not a list of names and servers"))?;
    match servers.get(NAME) {
        None => Ok(false),
        Some(found) if found == entry => Ok(true),
        Some(_) => Err(format!("it already has another server named {NAME}")),
    }
}

fn parse(text: &str) -> Result<Map<String, Value>, String> {
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(text) {
        Ok(Value::Object(settings)) => Ok(settings),
        Ok(_) => Err("it is not a JSON object".to_owned()),
        Err(e) => Err(format!(
            "it is not valid JSON, at line {} column {}",
            e.line(),
            e.column()
        )),
    }
}

fn print(settings: &Map<String, Value>) -> Result<String, String> {
    serde_json::to_string_pretty(settings)
        .map(|text| text + "\n")
        .map_err(|e| e.to_string())
}
