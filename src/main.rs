
use ara1555::{core, grafico, web};
use std::process::ExitCode;
fn lang(args: &[String]) -> &str {
    for w in args.windows(2) { if w[0] == "--lang" && (w[1] == "pt" || w[1] == "es") { return if w[1] == "pt" { "pt" } else { "es" }; } }
    "en"
}
fn print_summary(s: &core::Summary, lang: &str) {
    let title = match lang { "pt" => "Planejador de Audiência Pública", "es" => "Planificador de Audiencia Pública", _ => "Public Hearing Planner" };
    println!("ARA 1555 — {title} (demo, 2026-12-18)");
    for r in &s.rows { println!("- {:<28} {}", r.title, r.detail); }
    println!("score {}/100 · {} · {}", s.score, s.headline, s.kpi_values.join(" · "));
    for w in &s.warnings { println!("⚠ {w}"); }
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = lang(&args);
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => { println!("ara1555 1.0.0"); ExitCode::SUCCESS }
        "demo" => { print_summary(&core::demo(), lang); ExitCode::SUCCESS }
        "plan" => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1555 plan exemplo/hearing.json"); return ExitCode::from(2); };
            let raw = match std::fs::read_to_string(path) { Ok(r) => r, Err(e) => { eprintln!("{e}"); return ExitCode::FAILURE; } };
            match ara1555::json::parse(&raw).and_then(|v| core::analyze(&v)) {
                Ok(s) => { print_summary(&s, lang); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            let svg = grafico::chart_svg("ARA 1555 — Public Hearing Planner", "#f59e0b", &core::demo());
            match std::fs::write(out, svg) { Ok(()) => { println!("wrote {out}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
        }
        "serve" => match web::serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } },
        _ => { eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version  [--lang en|pt|es]"); ExitCode::from(2) }
    }
}
