//! ARA 1207 core: service numbers vs goals, latest-period attainment.
use crate::json::{parse, Value};
use std::collections::BTreeMap;
pub const DEMO_JSON: &str = r#"{"targets": {"csat_pct": 90, "sla_pct": 95, "first_contact_pct": 75, "response_min": 30, "resolution_hours": 24}, "periods": [{"label": "2026-10", "contacts": 1840, "csat_pct": 86, "sla_pct": 91, "first_contact_pct": 68, "response_min": 42, "resolution_hours": 31}, {"label": "2026-11", "contacts": 2015, "csat_pct": 89, "sla_pct": 94, "first_contact_pct": 72, "response_min": 34, "resolution_hours": 26}, {"label": "2026-12", "contacts": 2210, "csat_pct": 92, "sla_pct": 96, "first_contact_pct": 78, "response_min": 25, "resolution_hours": 20}]}"#;
fn r1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }
fn num(v: &Value, k: &str) -> Result<f64, String> {
    v.get(k).and_then(|x| x.as_f64()).ok_or_else(|| format!("missing number {k}"))
}
fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect::<BTreeMap<_, _>>())
}
pub fn report(input: &Value) -> Result<Value, String> {
    let targets = input.get("targets").ok_or("missing targets")?;
    let periods = input.get("periods").and_then(|p| p.as_arr())
        .filter(|p| !p.is_empty()).ok_or("expected {periods: [..]} non-empty")?;
    // (label, period key, target key, lower_is_better, unit)
    let metrics = [
        ("CSAT", "csat_pct", "csat_pct", false, "%"),
        ("SLA", "sla_pct", "sla_pct", false, "%"),
        ("First contact", "first_contact_pct", "first_contact_pct", false, "%"),
        ("Response", "response_min", "response_min", true, "min"),
        ("Resolution", "resolution_hours", "resolution_hours", true, "h"),
    ];
    let latest = periods.last().unwrap();
    let mut items = Vec::new();
    let mut goals_met = 0;
    for (label, key, tkey, lower, unit) in metrics {
        let actual = num(latest, key)?;
        let target = num(targets, tkey)?;
        if target <= 0.0 || actual < 0.0 { return Err(format!("invalid {key}")); }
        let attainment = if lower {
            if actual == 0.0 { 100.0 } else { target / actual * 100.0 }
        } else { actual / target * 100.0 };
        let met = attainment >= 100.0;
        if met { goals_met += 1; }
        let level = if met { "ok" } else if attainment >= 90.0 { "warning" } else { "critical" };
        items.push(obj(vec![
            ("title", Value::Str(label.into())),
            ("group", Value::Str(latest.get("label").and_then(|v| v.as_str()).unwrap_or("latest").into())),
            ("detail", Value::Str(format!("{actual}{unit} vs goal {target}{unit}"))),
            ("value", Value::Num(r1(attainment.min(100.0)))),
            ("attainment_pct", Value::Num(r1(attainment))),
            ("level", Value::Str(level.into())),
        ]));
    }
    let avg = |key: &str| -> Result<f64, String> {
        let mut s = 0.0;
        for p in periods { s += num(p, key)?; }
        Ok(r1(s / periods.len() as f64))
    };
    Ok(obj(vec![
        ("agente", Value::Str("ara1207".into())),
        ("summary", obj(vec![
            ("periods", Value::Num(periods.len() as f64)),
            ("avg_csat_pct", Value::Num(avg("csat_pct")?)),
            ("avg_sla_pct", Value::Num(avg("sla_pct")?)),
            ("avg_first_contact_pct", Value::Num(avg("first_contact_pct")?)),
            ("goals_met", Value::Num(goals_met as f64)),
            ("goals_total", Value::Num(metrics.len() as f64)),
        ])),
        ("items", Value::Arr(items)),
    ]))
}
pub fn demo() -> Value {
    let input = parse(DEMO_JSON).expect("demo json");
    let mut out = match report(&input).expect("demo report") {
        Value::Obj(m) => m, _ => unreachable!(),
    };
    out.insert("input".into(), input);
    Value::Obj(out)
}
pub fn grafico_svg() -> String {
    let d = demo();
    let items = d.get("items").and_then(|v| v.as_arr()).cloned().unwrap_or_default();
    let mut rows = String::new();
    for (i, it) in items.iter().enumerate() {
        let v = it.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let title = it.get("title").and_then(|x| x.as_str()).unwrap_or("");
        let level = it.get("level").and_then(|x| x.as_str()).unwrap_or("ok");
        let color = match level { "critical" => "#f87171", "warning" => "#facc15", _ => "#2dd4bf" };
        let w = (v / 100.0 * 520.0).round() as i64;
        rows.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#e6fffa\" font-family=\"sans-serif\" font-size=\"15\">{title}</text><rect x=\"210\" y=\"{}\" width=\"{w}\" height=\"22\" rx=\"11\" fill=\"{color}\"/><text x=\"{}\" y=\"{}\" fill=\"#a9c4c0\" font-family=\"sans-serif\" font-size=\"14\">{v}% of goal</text>\n",
            86 + i * 44, 68 + i * 44, 222 + w, 86 + i * 44));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 860 {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#041614\"/>\n<text x=\"24\" y=\"42\" fill=\"#2dd4bf\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\">ARA 1207 · Goal attainment, latest period (%)</text>\n{rows}</svg>\n",
        90 + items.len() * 44)
}
