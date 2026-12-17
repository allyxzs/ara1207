use ara1207::json::{parse, Value};
use ara1207::nucleo::{demo, grafico_svg, report, DEMO_JSON};
use ara1207::web::route;

#[test]
fn demo_summary_and_goals() {
    let d = demo();
    let s = d.get("summary").unwrap();
    assert_eq!(s.get("periods").unwrap().as_f64(), Some(3.0));
    assert_eq!(s.get("avg_csat_pct").unwrap().as_f64(), Some(89.0));
    assert_eq!(s.get("avg_sla_pct").unwrap().as_f64(), Some(93.7));
    assert_eq!(s.get("goals_met").unwrap().as_f64(), Some(5.0)); // latest period beats every goal
    assert_eq!(s.get("goals_total").unwrap().as_f64(), Some(5.0));
}
#[test]
fn lower_is_better_attainment() {
    let input = parse(r#"{"targets":{"csat_pct":90,"sla_pct":95,"first_contact_pct":75,"response_min":30,"resolution_hours":24},
      "periods":[{"label":"x","contacts":10,"csat_pct":45,"sla_pct":95,"first_contact_pct":75,"response_min":60,"resolution_hours":24}]}"#).unwrap();
    let r = report(&input).unwrap();
    let items = r.get("items").unwrap().as_arr().unwrap();
    assert_eq!(items[0].get("attainment_pct").unwrap().as_f64(), Some(50.0)); // CSAT half
    assert_eq!(items[0].get("level").unwrap().as_str(), Some("critical"));
    assert_eq!(items[3].get("attainment_pct").unwrap().as_f64(), Some(50.0)); // response 2x slower
    assert_eq!(r.get("summary").unwrap().get("goals_met").unwrap().as_f64(), Some(3.0));
}
#[test]
fn invalid_input_errors() {
    assert!(report(&parse("{}").unwrap()).is_err());
    assert!(report(&parse(r#"{"targets":{},"periods":[]}"#).unwrap()).is_err());
}
#[test]
fn json_roundtrip_and_escapes() {
    let v = parse(r#"{"a":"x\"y","b":[1,2.5,null,true]}"#).unwrap();
    let back = parse(&v.to_json()).unwrap();
    assert_eq!(v, back);
    assert!(parse("{oops").is_err());
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().starts_with("<svg"));
    assert!(grafico_svg().contains("#2dd4bf"));
}
#[test]
fn routes_health_demo_post_404() {
    let (code, _, body) = route("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert_eq!(parse(&body).unwrap().get("porta").unwrap().as_f64(), Some(12070.0));
    assert_eq!(route("GET", "/api/demo", "").0, 200);
    assert_eq!(route("POST", "/api/report", DEMO_JSON).0, 200);
    assert_eq!(route("POST", "/api/report", "{}").0, 400);
    assert_eq!(route("GET", "/nope", "").0, 404);
    assert!(route("GET", "/", "").2.contains("ARA 1207"));
}
#[test]
fn i18n_dictionaries_parity_selector_and_readmes() {
    let root = env!("CARGO_MANIFEST_DIR");
    let html = std::fs::read_to_string(format!("{root}/web/page.html")).unwrap();
    let start = html.find("id=\"i18n-data\"").unwrap();
    let json_start = html[start..].find('>').unwrap() + start + 1;
    let json_end = html[json_start..].find("</script>").unwrap() + json_start;
    let data = parse(&html[json_start..json_end]).unwrap();
    let keys = |v: &Value| -> Vec<String> {
        match v { Value::Obj(m) => m.keys().cloned().collect(), _ => vec![] }
    };
    let en = keys(data.get("en").unwrap());
    assert_eq!(keys(data.get("pt").unwrap()), en);
    assert_eq!(keys(data.get("es").unwrap()), en);
    for lang in ["en", "pt", "es"] {
        if let Value::Obj(m) = data.get(lang).unwrap() {
            assert!(m.values().all(|v| v.as_str().map(|s| !s.trim().is_empty()).unwrap_or(false)));
        }
        assert!(html.contains(&format!("data-lang=\"{lang}\"")));
    }
    assert!(html.contains("localStorage.getItem(\"ara1207-lang\") || \"en\""));
    assert!(html.contains("localStorage.setItem(\"ara1207-lang\""));
    assert!(html.contains("<html lang=\"en\">"));
    assert!(!html.contains("https://"));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(text[..400].contains(other), "{f} links {other}"); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:12070"));
    }
}
