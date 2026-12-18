
use crate::core;
use crate::json::parse;
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 15550;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1555 — Public Hearing Planner</title>
<style>
*{box-sizing:border-box}:root{--acc:#f59e0b;--acc2:#f97316;--mut:#a8b6c4}
body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,color-mix(in srgb,var(--acc) 32%,transparent),transparent),radial-gradient(800px 520px at 112% 112%,color-mix(in srgb,var(--acc2) 26%,transparent),transparent),#0a0e14;color:#f2f6fa}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,var(--acc),var(--acc2));color:#10131a}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:var(--mut);max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(280px,400px) 1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.scorebar{height:14px;border-radius:999px;background:rgba(255,255,255,.12);overflow:hidden;margin:14px 0 6px}
.scorebar i{display:block;height:100%;width:0;background:linear-gradient(90deg,var(--acc),var(--acc2));border-radius:999px;transition:width .6s}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:var(--mut);font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;align-items:center;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid var(--acc)}
.row.warn{border-color:#facc15}.row.bad{border-color:#ef4444}.row small{color:var(--mut)}
.bar{flex:1 1 120px;height:8px;border-radius:999px;background:rgba(255,255,255,.12);overflow:hidden}.bar i{display:block;height:100%;background:var(--acc)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#070b11;color:#eef6fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,var(--acc),var(--acc2));color:#10131a;cursor:pointer;margin-top:12px}
.note{color:var(--mut);font-size:14px;line-height:1.55;margin-top:18px}.warnbox{color:#fde68a}
.dial{position:relative;width:250px;height:250px;margin:auto;border-radius:50%;background:conic-gradient(var(--acc) 0 68%,rgba(255,255,255,.12) 68% 100%);display:grid;place-items:center}.dial:before{content:"";position:absolute;inset:16px;border-radius:50%;background:#0b1018}.needle{position:absolute;width:4px;height:96px;background:#fff;border-radius:4px;bottom:50%;left:calc(50% - 2px);transform-origin:bottom;transform:rotate(118deg);box-shadow:0 0 16px var(--acc)}.dialc{position:relative;text-align:center}.dialc b{font-size:44px;display:block}.dialc span{color:var(--mut);font-size:13px;text-transform:uppercase;letter-spacing:.1em}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1555</strong><span style="padding:8px 4px" data-i18n="local"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><div class="dial"><div class="needle"></div><div class="dialc"><b id="headline">–</b><span data-i18n="hero"></span></div></div>
<div class="scorebar"><i id="scorefill"></i></div>
<p><span data-i18n="score"></span>: <strong id="score">–</strong>/100</p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="k1"></span><b id="k1">–</b></div>
<div class="kpi"><span data-i18n="k2"></span><b id="k2">–</b></div>
<div class="kpi"><span data-i18n="k3"></span><b id="k3">–</b></div>
<div class="kpi"><span data-i18n="k4"></span><b id="k4">–</b></div></div>
<h2 data-i18n="list"></h2><div id="rows"></div><div id="warnings" class="note warnbox"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en": {"title": "Public Hearing Planner", "subtitle": "Speaking order, podium timer and readiness — before you take the microphone.", "hero": "Podium timer", "indicators": "Indicators", "k1": "Speakers", "k2": "Total minutes", "k3": "Over limit", "k4": "Ends at", "list": "Speaking order", "try": "Try your own data", "tryhint": "Paste JSON like the example and analyze locally — nothing leaves this machine.", "analyze": "Analyze", "score": "Score", "limits": "Planning aid only — this is not legal advice and does not replace a qualified lawyer, accountant or official body. Rules, deadlines and forms vary by place and change over time; confirm with official sources before acting.", "ok": "Analysis updated.", "err": "Invalid JSON or data — check the example shape.", "local": "Local & private · 127.0.0.1 only · no telemetry"}, "pt": {"title": "Planejador de Audiência Pública", "subtitle": "Ordem de fala, cronômetro do púlpito e preparo — antes de pegar o microfone.", "hero": "Cronômetro do púlpito", "indicators": "Indicadores", "k1": "Oradores", "k2": "Minutos totais", "k3": "Acima do limite", "k4": "Termina às", "list": "Ordem de fala", "try": "Teste com seus dados", "tryhint": "Cole JSON como o exemplo e analise localmente — nada sai desta máquina.", "analyze": "Analisar", "score": "Nota", "limits": "Apenas ajuda de planejamento — isto não é aconselhamento jurídico e não substitui advogado, contador ou órgão oficial qualificado. Regras, prazos e formulários variam por local e mudam com o tempo; confirme em fontes oficiais antes de agir.", "ok": "Análise atualizada.", "err": "JSON ou dados inválidos — confira o formato do exemplo.", "local": "Local e privado · só 127.0.0.1 · sem telemetria"}, "es": {"title": "Planificador de Audiencia Pública", "subtitle": "Orden de palabra, temporizador del podio y preparación, antes de tomar el micrófono.", "hero": "Temporizador del podio", "indicators": "Indicadores", "k1": "Oradores", "k2": "Minutos totales", "k3": "Sobre el límite", "k4": "Termina a las", "list": "Orden de palabra", "try": "Prueba con tus datos", "tryhint": "Pega JSON como el ejemplo y analiza localmente: nada sale de esta máquina.", "analyze": "Analizar", "score": "Nota", "limits": "Solo ayuda de planificación: esto no es asesoramiento legal y no sustituye a un abogado, contador u organismo oficial cualificado. Las reglas, plazos y formularios varían según el lugar y cambian con el tiempo; confirma en fuentes oficiales antes de actuar.", "ok": "Análisis actualizado.", "err": "JSON o datos no válidos: revisa el formato del ejemplo.", "local": "Local y privado · solo 127.0.0.1 · sin telemetría"}};
let lang=localStorage.getItem("ara1555-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data;
 document.getElementById("headline").textContent=d.headline;
 document.getElementById("score").textContent=d.score;
 document.getElementById("scorefill").style.width=Math.max(0,Math.min(100,d.score))+"%";
 ["k1","k2","k3","k4"].forEach((id,i)=>document.getElementById(id).textContent=d.kpi_values[i]);
 document.getElementById("rows").innerHTML=d.rows.map(r=>'<div class="row '+esc(r.status)+'"><strong>'+esc(r.title)+'</strong><small>'+esc(r.detail)+'</small><span class="bar"><i style="width:'+Math.max(0,Math.min(100,r.bar))+'%"></i></span></div>').join("");
 document.getElementById("warnings").innerHTML=d.warnings.map(w=>"⚠ "+esc(w)).join("<br>");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1555-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"start": "18:00", "limit_minutes": 3, "speakers": [{"name": "Ana Ribeiro", "topic": "Bus routes", "minutes": 3, "ready": true}, {"name": "Carlos Mota", "topic": "Street lighting", "minutes": 4, "ready": true}, {"name": "Beatriz Lima", "topic": "School meals", "minutes": 2, "ready": true}, {"name": "Diego Santos", "topic": "Park maintenance", "minutes": 3, "ready": false}, {"name": "Elisa Prado", "topic": "Clinic hours", "minutes": 5, "ready": true}, {"name": "Fabio Nunes", "topic": "Waste collection", "minutes": 3, "ready": false}]},null,2);
apply();
</script></body></html>"##;
pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1555\",\"porta\":{}}}", PORT) }
fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let msg = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let _ = stream.write_all(msg.as_bytes());
}
fn handle(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) { Ok(0) => break, Ok(m) => buf.extend_from_slice(&chunk[..m]), Err(_) => return }
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() {
                    if let Some(v) = line.strip_prefix("content-length:") {
                        content_length = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
        if buf.len() > 1_000_000 { break; }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, "200 OK", "text/html", PAGE),
        ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json", &health_json()),
        ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &core::demo().to_json()),
        ("POST", "/api/plan") => {
            match parse(body).and_then(|v| core::analyze(&v)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &s.to_json()),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
            }
        }
        _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ara1555 on http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        if let Ok(s) = stream { std::thread::spawn(move || handle(s)); }
    }
    Ok(())
}
