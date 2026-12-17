pub const PAGINA: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1379 — Folklore Atelier</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:#1a0f0d;color:#f5f1e8;padding:20px}
.wrap{max-width:980px;margin:auto;display:grid;gap:16px}.card{background:rgba(255,255,255,.07);backdrop-filter:blur(14px);border:1px solid rgba(255,255,255,.16);border-radius:24px;padding:22px;box-shadow:0 18px 50px #0008}
h1{font-size:clamp(28px,6vw,52px);margin:8px 0}.accent{color:#ff7a59}button,select{border:0;border-radius:999px;padding:11px 18px;font-weight:700;cursor:pointer}
button{background:linear-gradient(90deg,#ff7a59,#ffb347);color:#141414}select{background:#222;color:#fff}
textarea{width:100%;min-height:170px;border-radius:16px;padding:14px;background:#0008;color:#fff;border:1px solid #fff3}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}.big{font-size:42px;font-weight:800;color:#ff7a59}
.row{display:flex;gap:10px;flex-wrap:wrap;align-items:center;justify-content:space-between}.item{display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;padding:10px 0;border-bottom:1px solid #fff2}
.hero{border-radius:50% 50% 28px 28px;text-align:center}.flame{width:90px;height:90px;margin:0 auto;border-radius:50%;background:radial-gradient(circle at 50% 70%,#fff3,#ff7a59 45%,transparent 72%)}</style></head><body><main class="wrap">
<section class="card hero"><div class="flame"></div><div class="row"><span class="accent">ARA 1379 · 127.0.0.1:13790</span>
<label><span data-i18n="langLabel"></span> <select id="lang"><option value="en">EN</option><option value="pt">PT</option><option value="es">ES</option></select></label></div>
<h1 data-i18n="title"></h1><p data-i18n="subtitle"></p></section>
<section class="card"><label data-i18n="inputLabel"></label><p data-i18n="hint"></p><textarea id="input"></textarea>
<div class="row"><button id="demo" data-i18n="demoBtn"></button><button id="run" data-i18n="runBtn"></button><span id="status"></span></div></section>
<section class="card"><h2 data-i18n="results"></h2><div class="grid">
<div><div class="big" id="count">–</div><span data-i18n="count"></span></div>
<div><div class="big" id="average">–</div><span data-i18n="average"></span></div>
<div><div class="big" id="top" style="font-size:22px">–</div><span data-i18n="top"></span></div></div>
<h3 data-i18n="items"></h3><div id="items"></div><h3 data-i18n="warnings"></h3><ul id="warnings"></ul></section>
<footer class="card" data-i18n="footer"></footer></main>
<script>
const I18N={"en": {"title": "Folklore Atelier", "subtitle": "Creates projects inspired by folklore — Around the bonfire, every tale becomes a project.", "demoBtn": "Load demo", "runBtn": "Analyze", "inputLabel": "Input JSON", "results": "Results", "score": "Score", "items": "Items", "warnings": "Warnings", "footer": "Local and private: runs only on 127.0.0.1, no external network.", "langLabel": "Language", "hint": "Paste JSON or load the fixed offline demo.", "error": "Could not analyze. Check the JSON.", "ready": "Ready.", "average": "Average", "top": "Top item", "count": "Count"}, "pt": {"title": "Ateliê de Folclore", "subtitle": "Cria projetos inspirados em folclore — Ao redor da fogueira, cada conto vira projeto.", "demoBtn": "Carregar demo", "runBtn": "Analisar", "inputLabel": "JSON de entrada", "results": "Resultados", "score": "Pontuação", "items": "Itens", "warnings": "Avisos", "footer": "Local e privado: roda só em 127.0.0.1, sem rede externa.", "langLabel": "Idioma", "hint": "Cole o JSON ou carregue a demo fixa offline.", "error": "Não foi possível analisar. Confira o JSON.", "ready": "Pronto.", "average": "Média", "top": "Item principal", "count": "Quantidade"}, "es": {"title": "Taller de Folclore", "subtitle": "Crea proyectos inspirados en el folclore — Alrededor de la hoguera, cada cuento se vuelve proyecto.", "demoBtn": "Cargar demo", "runBtn": "Analizar", "inputLabel": "JSON de entrada", "results": "Resultados", "score": "Puntuación", "items": "Elementos", "warnings": "Avisos", "footer": "Local y privado: funciona solo en 127.0.0.1, sin red externa.", "langLabel": "Idioma", "hint": "Pega el JSON o carga la demo fija sin conexión.", "error": "No se pudo analizar. Revisa el JSON.", "ready": "Listo.", "average": "Promedio", "top": "Elemento principal", "count": "Cantidad"}};
const DEMO={"projects": [{"name": "Festa do Boi de Papel", "tradition": "Bumba meu boi", "region": "Maranhão", "motifs": ["boi", "fogueira", "bordado"], "materials": ["papel", "tecido", "madeira"], "community_consent": true, "risk": "low"}, {"name": "Saci de Barro", "tradition": "Saci-Pererê", "region": "Vale do Paraíba", "motifs": ["gorro", "redemoinho"], "materials": ["barro", "palha"], "community_consent": true, "risk": "medium"}, {"name": "Curupira Sonoro", "tradition": "Curupira", "region": "Amazônia", "motifs": ["floresta", "pegadas", "sons"], "materials": ["bambu"], "community_consent": false, "risk": "high"}]};
let lang=localStorage.getItem("ara1379-lang")||"en"; if(!I18N[lang])lang="en";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.getElementById("lang").value=lang;
document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
document.getElementById("status").textContent=I18N[lang].ready;}
document.getElementById("lang").addEventListener("change",e=>{lang=e.target.value;localStorage.setItem("ara1379-lang",lang);apply();});
document.getElementById("demo").onclick=()=>{document.getElementById("input").value=JSON.stringify(DEMO,null,2);run();};
async function run(){try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
if(!r.ok)throw new Error(r.status);const d=await r.json();
document.getElementById("count").textContent=d.summary.count;document.getElementById("average").textContent=d.summary.average_score;
document.getElementById("top").textContent=d.summary.top;
document.getElementById("items").innerHTML=d.items.map(i=>'<div class="item"><span>'+i.name+'<br><small>'+i.detail+'</small></span><b class="accent">'+I18N[lang].score+': '+i.score+'</b></div>').join("");
document.getElementById("warnings").innerHTML=d.warnings.map(w=>"<li>"+w+"</li>").join("");
document.getElementById("status").textContent=I18N[lang].ready;}catch(e){document.getElementById("status").textContent=I18N[lang].error;}}
document.getElementById("run").onclick=run;apply();
</script></body></html>"#;

use crate::json::parse;
use crate::nucleo::{demo, plan, to_json};
use std::io::{Read, Write};
use std::net::TcpListener;
pub fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13790").expect("bind 127.0.0.1:13790");
    println!("ARA 1379 at http://127.0.0.1:13790");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = vec![0u8; 65536];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let line = head.lines().next().unwrap_or("");
    let (code, ctype, payload) = if line.starts_with("GET /api/health") {
        (200, "application/json", r#"{"ok":true,"agente":"ara1379","porta":13790}"#.to_string())
    } else if line.starts_with("GET /api/demo") {
        (200, "application/json", to_json(&demo()))
    } else if line.starts_with("POST /api/plan") {
        match parse(body).and_then(|v| plan(&v)) {
            Ok(o) => (200, "application/json", to_json(&o)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
        }
    } else {
        (200, "text/html; charset=utf-8", PAGINA.to_string())
    };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, payload.len(), payload);
    let _ = s.write_all(resp.as_bytes());
}
