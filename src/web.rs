use crate::nucleo::analyze;
use crate::{demo_result, json, AGENT, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;

/// Trilingual EN/PT/ES page (English default, saved preference).
pub const PAGE: &str = r##"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 1879 — EV Home Charging Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#22d3ee33,transparent),#070b16;color:#eef2ff}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px)}
h1{margin:0;font-size:clamp(26px,4vw,42px);letter-spacing:-.02em}h1 em{color:#22d3ee;font-style:normal}
.sub{color:#aab6d3;max-width:640px;margin:6px 0 0}.pill{display:inline-block;padding:5px 12px;border:1px solid #22d3ee88;border-radius:999px;color:#22d3ee;font-size:13px}
.langs{display:flex;gap:6px;align-items:center;flex-wrap:wrap}.langs button{background:rgba(255,255,255,.07);color:#eef2ff;border:1px solid rgba(255,255,255,.2);padding:8px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#22d3ee;color:#0b1020;border-color:#22d3ee}
.wrap{display:grid;gap:18px;padding:0 clamp(16px,4vw,44px) 34px;align-items:start}
@media(max-width:820px){.wrap{grid-template-columns:1fr!important}.hero{grid-column:auto!important;grid-row:auto!important}}
.card{background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.hero svg{width:100%;height:auto;display:block}.cap{color:#aab6d3;margin:10px 2px 0}
.ctl{display:block;margin:16px 0}.ctl span{color:#c7d2ee}.ctl b{color:#22d3ee;margin-left:8px;font-size:20px}
input[type=range]{width:100%;accent-color:#22d3ee;height:34px}
button.run{background:#22d3ee;color:#0b1020;border:0;border-radius:999px;padding:12px 24px;font-weight:800;cursor:pointer;font-size:16px}
.big{font-size:clamp(34px,5vw,54px);font-weight:850;color:#22d3ee;line-height:1.05;overflow-wrap:anywhere}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;align-items:baseline;padding:12px 0;border-bottom:1px solid rgba(255,255,255,.09)}
.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.12);overflow:hidden;flex:1 1 140px}.bar i{display:block;height:100%;background:linear-gradient(90deg,#22d3ee,#fff);border-radius:99px}
.mut{color:#aab6d3;font-size:14px}footer{padding:0 clamp(16px,4vw,44px) 30px;color:#8b98b8;font-size:14px}
.wrap{grid-template-columns:1.15fr .85fr}.hero{min-height:340px}
</style></head><body>
<header><div><span class="pill">ARA 1879 · 127.0.0.1:18790</span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><span class="mut" data-i18n="lang"></span><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main class="wrap">
<section class="card hero"><svg viewBox="0 0 640 260" role="img"><rect x="30" y="20" width="580" height="220" rx="22" fill="rgba(255,255,255,.06)" stroke="rgba(255,255,255,.18)"/><rect x="70" y="52" width="110" height="150" rx="16" fill="#0b1020" stroke="#22d3ee" stroke-width="4"/><circle cx="125" cy="102" r="24" fill="none" stroke="#22d3ee" stroke-width="6"/><rect x="96" y="150" width="58" height="12" rx="6" fill="#22d3ee"/><path d="M180 150 C280 230 360 120 452 158" fill="none" stroke="#22d3ee" stroke-width="7" stroke-linecap="round"/><path d="M420 196 q14-44 74-48 l70 4 q40 6 48 44 Z" fill="rgba(255,255,255,.16)"/><circle cx="468" cy="202" r="17" fill="#0b1020" stroke="#fff" stroke-width="4"/><circle cx="566" cy="202" r="17" fill="#0b1020" stroke="#fff" stroke-width="4"/><rect x="70" y="216" width="300" height="14" rx="7" fill="rgba(255,255,255,.14)"/><rect id="heroMark" x="70" y="216" width="180" height="14" rx="7" fill="#22d3ee"/></svg><p class="cap" data-i18n="hero"></p></section>
<section class="card"><label class="ctl"><span data-i18n="slider1"></span><b id="val1"></b><input id="slider1" type="range" min="50" max="100" step="5" value="80" data-field="soc_target" data-unit="%"></label><label class="ctl"><span data-i18n="slider2"></span><b id="val2"></b><input id="slider2" type="range" min="30" max="100" step="2" value="58" data-field="battery_kwh" data-unit=" kWh"></label><button class="run" id="runBtn" data-i18n="run"></button>
<p class="mut" data-i18n="best"></p><div class="big" id="best">—</div>
<p class="mut"><span data-i18n="primary"></span>: <b id="primary">—</b><br><span data-i18n="secondary"></span>: <b id="secondary">—</b></p></section>
<section class="card"><h2 data-i18n="results"></h2><div id="rows"></div>
<h3 data-i18n="warnings"></h3><ul id="warn"></ul></section>
</main><footer data-i18n="footer"></footer>
<script>
var I18N={en:{run:"Recalculate",results:"Results",score:"Score",best:"Best pick",warnings:"Warnings",none:"No warnings for this scenario.",footer:"Local only · 127.0.0.1 · no account, no tracking, your data never leaves this machine.",lang:"Language",primary:"Energy to buy",secondary:"Saving vs peak",title:"EV Home Charging Planner",subtitle:"The garage wall that fills the battery while you sleep.",hero:"Garage charger wall: cable, wallbox and the night window.",slider1:"Target charge",slider2:"Battery size",v_fast:"Fast, fits any evening",v_ok:"Fits the night window",v_slow:"Slow — plug in early",w_long_charge:"The portable charger needs more than ten hours.",w_target_high:"Charging past 90% daily is harder on the battery."},pt:{run:"Recalcular",results:"Resultados",score:"Pontuação",best:"Melhor escolha",warnings:"Alertas",none:"Sem alertas neste cenário.",footer:"Só local · 127.0.0.1 · sem conta, sem rastreio, seus dados nunca saem desta máquina.",lang:"Idioma",primary:"Energia a comprar",secondary:"Economia vs ponta",title:"Planejador de Recarga Elétrica em Casa",subtitle:"A parede da garagem que enche a bateria enquanto você dorme.",hero:"Parede do carregador: cabo, wallbox e a janela da noite.",slider1:"Carga alvo",slider2:"Tamanho da bateria",v_fast:"Rápido, cabe em qualquer noite",v_ok:"Cabe na janela da noite",v_slow:"Lento — plugue cedo",w_long_charge:"O carregador portátil precisa de mais de dez horas.",w_target_high:"Passar de 90% todo dia desgasta mais a bateria."},es:{run:"Recalcular",results:"Resultados",score:"Puntuación",best:"Mejor opción",warnings:"Avisos",none:"Sin avisos en este escenario.",footer:"Solo local · 127.0.0.1 · sin cuenta, sin rastreo, tus datos nunca salen de esta máquina.",lang:"Idioma",primary:"Energía a comprar",secondary:"Ahorro vs punta",title:"Planificador de Carga Eléctrica en Casa",subtitle:"La pared del garaje que llena la batería mientras duermes.",hero:"Pared del cargador: cable, wallbox y la ventana nocturna.",slider1:"Carga objetivo",slider2:"Tamaño de batería",v_fast:"Rápido, cabe en cualquier noche",v_ok:"Cabe en la ventana nocturna",v_slow:"Lento — enchufa temprano",w_long_charge:"El cargador portátil necesita más de diez horas.",w_target_high:"Pasar del 90% a diario desgasta más la batería."}};
var DEMO={"battery_kwh":58,"soc_start":32,"soc_target":80,"efficiency":0.9,"offpeak_price":0.18,"peak_price":0.42,"departure_hour":7,"chargers":[{"name":"Portable 2.3 kW","kw":2.3},{"name":"Wallbox 3.7 kW","kw":3.7},{"name":"Wallbox 7.4 kW","kw":7.4},{"name":"Wallbox 11 kW","kw":11}]};
var lang=localStorage.getItem("ara1879-lang")||"en"; if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function applyLang(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.getAttribute("data-i18n"));});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.className=b.getAttribute("data-lang")===lang?"on":"";});
 document.querySelectorAll("input[type=range]").forEach(function(s,i){document.getElementById("val"+(i+1)).textContent=s.value+s.getAttribute("data-unit");});}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara1879-lang",lang);applyLang();run();};});
function payload(){var p=JSON.parse(JSON.stringify(DEMO));
 document.querySelectorAll("input[type=range]").forEach(function(s){p[s.getAttribute("data-field")]=parseFloat(s.value);});return p;}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function run(){applyLang();
 var s=document.querySelector("input[type=range]");var mark=document.getElementById("heroMark");
 if(mark&&s){var f=(parseFloat(s.value)-parseFloat(s.min))/(parseFloat(s.max)-parseFloat(s.min)||1);
  if(mark.tagName==="circle")mark.setAttribute("cx",60+f*520);else mark.setAttribute("width",40+f*480);}
 fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
 .then(function(r){return r.json();}).then(function(d){
  document.getElementById("best").textContent=d.best;
  document.getElementById("primary").textContent=d.primary;
  document.getElementById("secondary").textContent=d.secondary;
  document.getElementById("rows").innerHTML=d.items.map(function(it){
   return '<div class="row"><b>'+esc(it.name)+'</b><span class="mut">'+esc(it.detail)+'</span><div class="bar"><i style="width:'+Math.max(0,Math.min(100,it.score))+'%"></i></div><span>'+t("score")+" "+it.score+'</span><span class="pill">'+esc(t("v_"+it.verdict))+"</span></div>";}).join("");
  document.getElementById("warn").innerHTML=d.warnings.length?d.warnings.map(function(w){return "<li>"+esc(t("w_"+w))+"</li>";}).join(""):"<li>"+esc(t("none"))+"</li>";
 }).catch(function(){document.getElementById("best").textContent="—";});}
document.getElementById("runBtn").onclick=run;
document.querySelectorAll("input[type=range]").forEach(function(s){s.oninput=run;});
applyLang();run();
</script></body></html>
"##;

pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1879 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = vec![0u8; 65536];
    let read = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..read]).to_string();
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let mut body = parts.next().unwrap_or("").to_string();
    let content_length: usize = head.lines()
        .find(|l| l.to_lowercase().starts_with("content-length:"))
        .and_then(|l| l.split(':').nth(1)).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    while body.len() < content_length {
        let mut more = vec![0u8; 8192];
        match s.read(&mut more) { Ok(0) | Err(_) => break,
            Ok(k) => body.push_str(&String::from_utf8_lossy(&more[..k])) }
    }
    let first = head.lines().next().unwrap_or("");
    let (code, ctype, payload) = if first.starts_with("GET / ") || first.starts_with("GET / HTTP") {
        (200, "text/html; charset=utf-8", PAGE.to_string())
    } else if first.starts_with("GET /api/health") {
        (200, "application/json", format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENT, PORT))
    } else if first.starts_with("GET /api/demo") {
        (200, "application/json", demo_result().to_json())
    } else if first.starts_with("POST /api/plan") {
        match json::parse(&body) {
            Ok(p) => (200, "application/json", analyze(&p).to_json()),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
        }
    } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, payload.len(), payload);
    let _ = s.write_all(resp.as_bytes());
}
