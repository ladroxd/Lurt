//! Lurt's built-in extensions, each switched on or off in Settings > Extensions: the
//! YouTube ad blocker, the currency converter and the page translator.

use std::{fs, path::PathBuf, thread, time::Duration, time::SystemTime};

use serde_json::{Value, json};
use tao::event_loop::EventLoopProxy;

use crate::{Ev, store::Settings};

/// Runs before a page's own scripts, in every frame.
pub const YOUTUBE_JS: &str = include_str!("youtube.js");

const RATES_URL: &str = "https://open.er-api.com/v6/latest/USD";
const TRANSLATE_URL: &str = "https://translate.googleapis.com/translate_a/t?client=gtx&sl=auto&format=text&tl=";
/// Rates are published daily.
const RATES_AGE: Duration = Duration::from_secs(60 * 60 * 12);

/// Languages offered in Settings, as (code, name). Keep in step with `LANGS` in app.js.
const LANGS: &[(&str, &str)] = &[
    ("en", "English"), ("fr", "French"), ("es", "Spanish"), ("de", "German"), ("it", "Italian"), ("pt", "Portuguese"),
    ("nl", "Dutch"), ("ar", "Arabic"), ("ru", "Russian"), ("tr", "Turkish"), ("pl", "Polish"), ("sv", "Swedish"),
    ("zh-CN", "Chinese"), ("ja", "Japanese"), ("ko", "Korean"), ("hi", "Hindi"),
];

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10))).build().into()
}

/// Whether the converter works on a site.
pub fn converts(s: &Settings, host: &str) -> bool {
    s.currency && !s.currency_off.iter().any(|h| h == host)
}

/// Whether the translator is offered on a site.
pub fn translates_on(s: &Settings, host: &str) -> bool {
    s.translate && !s.translate_off.iter().any(|h| h == host)
}

/// What to run on a page once it has loaded. `rates` is a JSON object of rates per US dollar.
pub fn page_scripts(s: &Settings, rates: Option<&str>, host: &str, private: bool, prices_paused: bool) -> String {
    let mut js = String::new();
    if let Some(rates) = rates.filter(|_| converts(s, host) && !prices_paused) {
        let cfg = format!(r#"{{"to":{},"rates":{rates}}}"#, json!(s.currency_to));
        js.push_str(&include_str!("currency.js").replace("__CFG__", &cfg));
    }
    if translates_on(s, host) {
        let (code, name) = LANGS.iter().find(|(c, _)| *c == s.translate_to).unwrap_or(&LANGS[0]);
        // A private tab's text is only sent when you press the button.
        let cfg = json!({ "to": code, "name": name, "auto": s.translate_auto && !private });
        js.push_str(&include_str!("translate.js").replace("__CFG__", &cfg.to_string()));
    }
    js
}

/// Send the saved exchange rates, then fresh ones if those are old. Arrives as `Ev::Rates`.
pub fn load_rates(dir: PathBuf, proxy: EventLoopProxy<Ev>) {
    thread::spawn(move || {
        let cache = dir.join("rates.json");
        if let Ok(saved) = fs::read_to_string(&cache) {
            let _ = proxy.send_event(Ev::Rates(saved));
        }
        let fresh = fs::metadata(&cache)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .is_some_and(|age| age < RATES_AGE);
        if fresh {
            return;
        }
        let text = agent().get(RATES_URL).call().ok().and_then(|mut r| r.body_mut().read_to_string().ok());
        if let Some(rates) = text.as_deref().and_then(parse_rates) {
            let _ = fs::write(&cache, &rates);
            let _ = proxy.send_event(Ev::Rates(rates));
        }
    });
}

/// The rates object of the service's answer, keeping only well-formed entries.
fn parse_rates(text: &str) -> Option<String> {
    let v: Value = serde_json::from_str(text).ok()?;
    let rates: serde_json::Map<String, Value> = v["rates"]
        .as_object()?
        .iter()
        .filter(|(k, n)| k.len() == 3 && n.as_f64().is_some_and(|n| n > 0.0))
        .map(|(k, n)| (k.clone(), n.clone()))
        .collect();
    rates.contains_key("USD").then(|| Value::Object(rates).to_string())
}

/// Translate a page's texts with Google Translate; the answer arrives as `Ev::Translated`.
pub fn translate(tab: u32, request: u64, texts: Vec<String>, to: String, proxy: EventLoopProxy<Ev>) {
    thread::spawn(move || {
        let url = format!("{TRANSLATE_URL}{to}");
        let form: Vec<(&str, &str)> = texts.iter().map(|t| ("q", t.as_str())).collect();
        let answer = agent()
            .post(&url)
            .send_form(form)
            .ok()
            .and_then(|mut r| r.body_mut().with_config().limit(1024 * 1024).read_to_string().ok())
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            // One [translation, source language] pair per text.
            .filter(|v| v.as_array().is_some_and(|a| a.len() == texts.len()));
        let _ = proxy.send_event(Ev::Translated(tab, request, answer.unwrap_or(Value::Null)));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rates() {
        assert_eq!(parse_rates(r#"{"rates":{"USD":1,"EUR":0.9,"BAD":"x"}}"#).as_deref(), Some(r#"{"EUR":0.9,"USD":1}"#));
        assert_eq!(parse_rates(r#"{"result":"error"}"#), None);
    }

    /// Calls the real service: `cargo test translates -- --ignored`
    #[test]
    #[ignore]
    fn translates() {
        let texts = ["Bonjour le monde", "Guten Morgen"];
        let form: Vec<(&str, &str)> = texts.iter().map(|t| ("q", *t)).collect();
        let text = agent().post(&format!("{TRANSLATE_URL}en")).send_form(form).unwrap().body_mut().read_to_string().unwrap();
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()[1][0], "Good morning");
    }
}
