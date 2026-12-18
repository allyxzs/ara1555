
use ara1555::{core, grafico, json, web};
#[test] fn demo_schedule() { let s = core::demo(); assert_eq!(s.rows.len(), 6); assert_eq!(s.headline, "18:20"); assert_eq!(s.kpi_values[2], "2"); }
#[test] fn rejects_empty_and_bad_minutes() {
    assert!(core::analyze(&json::parse(r#"{"speakers":[]}"#).unwrap()).is_err());
    assert!(core::analyze(&json::parse(r#"{"speakers":[{"name":"A","minutes":0}]}"#).unwrap()).is_err());
    assert!(core::analyze(&json::parse(r#"{"start":"25:00","speakers":[{"name":"A","minutes":2}]}"#).unwrap()).is_err());
}
#[test] fn health_json() { assert_eq!(web::health_json(), "{\"ok\":true,\"agente\":\"ara1555\",\"porta\":15550}"); }
#[test] fn page_trilingual() {
    for key in ["title", "subtitle", "hero", "indicators", "k1", "k2", "k3", "k4", "list", "try", "tryhint", "analyze", "score", "limits", "ok", "err", "local"] {
        assert_eq!(web::PAGE.matches(&format!("\"{key}\":")).count(), 3, "key {key} in en/pt/es");
    }
    assert!(web::PAGE.contains("data-lang=\"en\"") && web::PAGE.contains("data-lang=\"pt\"") && web::PAGE.contains("data-lang=\"es\""));
    assert!(web::PAGE.contains("localStorage.getItem(\"ara1555-lang\")"));
    assert!(web::PAGE.contains("127.0.0.1") || web::PAGE.contains("local"));
}
#[test] fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{f} links");
        assert!(txt.contains("assets/demo.gif") && txt.contains("assets/print.png") && txt.contains("assets/grafico.svg"));
    }
}
#[test] fn grafico_deterministic() {
    let a = grafico::chart_svg("ARA 1555 — Public Hearing Planner", "#f59e0b", &core::demo());
    let b = grafico::chart_svg("ARA 1555 — Public Hearing Planner", "#f59e0b", &core::demo());
    assert_eq!(a, b); assert!(a.contains("#f59e0b"));
}
#[test] fn json_roundtrip_demo() { let s = core::demo().to_json(); assert!(json::parse(&s).is_ok()); }
