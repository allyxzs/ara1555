pub const EXAMPLE_JSON: &str = r#"{"start": "18:00", "limit_minutes": 3, "speakers": [{"name": "Ana Ribeiro", "topic": "Bus routes", "minutes": 3, "ready": true}, {"name": "Carlos Mota", "topic": "Street lighting", "minutes": 4, "ready": true}, {"name": "Beatriz Lima", "topic": "School meals", "minutes": 2, "ready": true}, {"name": "Diego Santos", "topic": "Park maintenance", "minutes": 3, "ready": false}, {"name": "Elisa Prado", "topic": "Clinic hours", "minutes": 5, "ready": true}, {"name": "Fabio Nunes", "topic": "Waste collection", "minutes": 3, "ready": false}]}"#;

use crate::json::{escape, parse, Value};
#[derive(Debug, Clone)]
pub struct Row { pub title: String, pub detail: String, pub status: String, pub bar: f64 }
#[derive(Debug, Clone)]
pub struct Summary { pub score: i64, pub headline: String, pub kpi_values: [String; 4], pub rows: Vec<Row>, pub warnings: Vec<String> }
impl Summary {
    pub fn to_json(&self) -> String {
        let rows: Vec<String> = self.rows.iter().map(|r| format!(
            "{{\"title\":\"{}\",\"detail\":\"{}\",\"status\":\"{}\",\"bar\":{:.1}}}",
            escape(&r.title), escape(&r.detail), escape(&r.status), r.bar)).collect();
        let warns: Vec<String> = self.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
        let kpis: Vec<String> = self.kpi_values.iter().map(|k| format!("\"{}\"", escape(k))).collect();
        format!("{{\"score\":{},\"headline\":\"{}\",\"kpi_values\":[{}],\"rows\":[{}],\"warnings\":[{}]}}",
            self.score, escape(&self.headline), kpis.join(","), rows.join(","), warns.join(","))
    }
}
pub fn demo_input() -> Value { parse(EXAMPLE_JSON).expect("embedded example is valid") }
pub fn demo() -> Summary { analyze(&demo_input()).expect("demo analyzes") }
pub fn clamp_score(x: f64) -> i64 { x.round().clamp(0.0, 100.0) as i64 }

fn parse_time(s: &str) -> Result<i64, String> {
    let mut it = s.split(':');
    let h: i64 = it.next().and_then(|x| x.parse().ok()).ok_or("start must be HH:MM")?;
    let m: i64 = it.next().and_then(|x| x.parse().ok()).ok_or("start must be HH:MM")?;
    if !(0..24).contains(&h) || !(0..60).contains(&m) { return Err("start must be HH:MM".into()); }
    Ok(h * 60 + m)
}
fn fmt_time(mins: i64) -> String { format!("{:02}:{:02}", (mins / 60) % 24, mins % 60) }
pub fn analyze(input: &Value) -> Result<Summary, String> {
    let start = parse_time(input.get("start").and_then(|v| v.as_str()).unwrap_or("18:00"))?;
    let limit = input.get("limit_minutes").and_then(|v| v.as_f64()).unwrap_or(3.0);
    if !(1.0..=15.0).contains(&limit) { return Err("limit_minutes must be 1..15".into()); }
    let speakers = input.get("speakers").and_then(|v| v.as_arr()).ok_or("speakers array required")?;
    if speakers.is_empty() { return Err("at least one speaker required".into()); }
    let mut clock = start; let mut total = 0.0; let mut over = 0; let mut ready = 0;
    let mut rows = Vec::new(); let mut warnings = Vec::new();
    for sp in speakers {
        let name = sp.get("name").and_then(|v| v.as_str()).ok_or("speaker.name required")?;
        let topic = sp.get("topic").and_then(|v| v.as_str()).unwrap_or("");
        let minutes = sp.get("minutes").and_then(|v| v.as_f64()).ok_or("speaker.minutes required")?;
        if minutes <= 0.0 || minutes > 30.0 { return Err("speaker.minutes must be 1..30".into()); }
        let is_ready = sp.get("ready").and_then(|v| v.as_bool()).unwrap_or(false);
        if is_ready { ready += 1; }
        let status = if minutes > limit { over += 1; warnings.push(format!("{name} speaks {minutes:.0} min, over the {limit:.0} min limit")); "bad" }
            else if !is_ready { "warn" } else { "ok" };
        let slot = format!("{}–{}", fmt_time(clock), fmt_time(clock + minutes.round() as i64));
        rows.push(Row { title: name.to_string(),
            detail: format!("{slot} · {topic} · {:.0} min{}", minutes, if is_ready { "" } else { " · not ready" }),
            status: status.into(), bar: minutes / limit * 100.0 });
        clock += minutes.round() as i64; total += minutes;
    }
    if total > 120.0 { warnings.push(format!("total speaking time {total:.0} min exceeds a 2 h hearing block")); }
    let ready_pct = ready as f64 / speakers.len() as f64 * 100.0;
    let score = clamp_score(ready_pct - over as f64 * 10.0);
    Ok(Summary { score, headline: fmt_time(clock),
        kpi_values: [speakers.len().to_string(), format!("{total:.0}"), over.to_string(), fmt_time(clock)],
        rows, warnings })
}
