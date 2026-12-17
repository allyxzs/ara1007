//! Local web page + JSON API. Binds only to 127.0.0.1:10070.
//! Trilingual UI (EN default / PT / ES), preference in localStorage.

use crate::json::{get_number, get_string};
use crate::nucleo::{atlas_json, demo_json};
use crate::{health_json, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1007 · Forest Atlas</title>
<style>
:root{--bg:#03100b;--panel:rgba(10,42,30,.72);--line:rgba(110,231,183,.22);--txt:#ecfdf5;--mut:#9fd8bd;--em:#10b981;--tur:#2dd4bf;--cyan:#22d3ee}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--txt);background:radial-gradient(900px 500px at 15% -10%,rgba(16,185,129,.35),transparent 60%),radial-gradient(800px 500px at 95% 0%,rgba(34,211,238,.22),transparent 55%),var(--bg);min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{margin:0;font-size:clamp(30px,5vw,50px);letter-spacing:-.02em}
h1 .n{color:var(--tur)} .sub{color:var(--mut);max-width:640px;margin:8px 0 0;line-height:1.5}
.lang{display:flex;gap:6px;background:var(--panel);border:1px solid var(--line);border-radius:999px;padding:5px;backdrop-filter:blur(10px)}
.lang button{border:0;background:transparent;color:var(--mut);font-weight:700;padding:8px 16px;border-radius:999px;cursor:pointer}
.lang button.on{background:linear-gradient(120deg,var(--em),var(--tur));color:#022c1e}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin:22px 0}
.kpi{background:var(--panel);border:1px solid var(--line);border-radius:20px;padding:16px;backdrop-filter:blur(10px)}
.kpi b{display:block;font-size:32px;color:#fff}.kpi span{color:var(--mut);font-size:13px}
.controls{display:flex;flex-wrap:wrap;gap:10px;margin:0 0 16px}
.controls input,.controls select{flex:1 1 220px;min-width:0;background:rgba(3,24,17,.85);border:1px solid var(--line);color:var(--txt);border-radius:999px;padding:13px 18px;font-size:16px}
.grid{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(280px,1fr);gap:16px}
@media(max-width:820px){.grid{grid-template-columns:minmax(0,1fr)}}
.card{background:var(--panel);border:1px solid var(--line);border-radius:26px;padding:18px;backdrop-filter:blur(12px)}
.card h2{margin:0 0 4px;font-size:20px}.hint{color:var(--mut);font-size:14px;margin:0 0 12px;line-height:1.45}
.map{position:relative;height:480px;border-radius:20px;overflow:hidden;cursor:crosshair;background:radial-gradient(300px 200px at 25% 35%,rgba(16,185,129,.30),transparent 70%),radial-gradient(280px 220px at 80% 25%,rgba(45,212,191,.24),transparent 70%),radial-gradient(260px 200px at 55% 75%,rgba(163,230,53,.16),transparent 70%),linear-gradient(160deg,#06231a,#031711 60%,#04202a)}
.map:before{content:"";position:absolute;inset:0;background:repeating-linear-gradient(0deg,transparent 0 47px,rgba(110,231,183,.07) 47px 48px),repeating-linear-gradient(90deg,transparent 0 47px,rgba(110,231,183,.07) 47px 48px)}
.frag{position:absolute;transform:translate(-50%,-50%);border:2px solid rgba(236,253,245,.55);cursor:pointer;display:flex;align-items:center;justify-content:center;text-align:center;padding:4px;color:#ecfdf5;font-size:11px;font-weight:700;line-height:1.15;transition:opacity .2s,box-shadow .2s}
.frag:hover{box-shadow:0 0 0 4px rgba(45,212,191,.35),0 0 28px rgba(16,185,129,.55)}
.frag.dim{opacity:.22}.frag.sel{box-shadow:0 0 0 3px #fff,0 0 34px rgba(45,212,191,.8);z-index:3}
.pin{position:absolute;width:14px;height:14px;border-radius:50%;background:#fff;border:3px solid var(--cyan);transform:translate(-50%,-50%);z-index:4;pointer-events:none;box-shadow:0 0 18px var(--cyan)}
.pill{display:inline-block;padding:4px 12px;border-radius:999px;background:rgba(45,212,191,.16);border:1px solid var(--line);color:var(--tur);font-size:13px;font-weight:700}
.rows{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-top:14px}
.row{background:rgba(3,24,17,.6);border:1px solid var(--line);border-radius:16px;padding:10px 12px}
.row span{display:block;color:var(--mut);font-size:12px}.row b{font-size:17px}
ul{margin:8px 0 0;padding-left:18px;color:#d1fae5;line-height:1.6}
.bar{display:grid;grid-template-columns:minmax(110px,1fr) minmax(0,2fr) auto;gap:10px;align-items:center;margin:10px 0;font-size:14px}
.track{height:14px;border-radius:999px;background:rgba(3,24,17,.8);overflow:hidden}.fill{height:100%;border-radius:999px;background:linear-gradient(90deg,var(--em),var(--tur))}
footer{color:#6fae90;font-size:13px;margin-top:22px;line-height:1.6}
</style>
</head>
<body>
<div class="wrap">
<header>
<div>
<h1><span class="n">ARA 1007</span> · <span data-i18n="title"></span></h1>
<p class="sub" data-i18n="subtitle"></p>
</div>
<nav class="lang" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
</nav>
</header>

<section class="kpis">
<div class="kpi"><b id="kFrag">–</b><span data-i18n="stat_fragments"></span></div>
<div class="kpi"><b id="kArea">–</b><span data-i18n="stat_area"></span></div>
<div class="kpi"><b id="kSpecies">–</b><span data-i18n="stat_species"></span></div>
<div class="kpi"><b id="kTrails">–</b><span data-i18n="stat_trails"></span></div>
</section>

<div class="controls">
<input id="q" type="search" data-i18n-ph="search_ph" aria-label="Search">
<select id="biome" aria-label="Biome"></select>
</div>

<div class="grid">
<section class="card">
<h2 data-i18n="map_title"></h2>
<p class="hint" data-i18n="map_hint"></p>
<div class="map" id="map"></div>
<p class="hint" id="nearestLine" style="margin-top:12px"></p>
</section>
<aside class="card">
<h2 data-i18n="detail_title"></h2>
<div id="detail"><p class="hint" data-i18n="select_hint"></p></div>
<h2 style="margin-top:26px" data-i18n="stats_title"></h2>
<div id="stats"></div>
<p class="hint" id="resultsLine" style="margin-top:14px"></p>
</aside>
</div>
<footer data-i18n="footer_note"></footer>
</div>
<script>
const I18N = {
en:{
"title":"Forest Atlas","subtitle":"A local atlas of forest fragments: biomes, species and trails on a dark canopy map. Click a fragment for its file card, or click anywhere on the map to find the nearest one.",
"search_ph":"Search name, species or trail…","all_biomes":"All biomes","biome_rainforest":"Tropical rainforest","biome_cloud":"Cloud forest","biome_mangrove":"Mangrove","biome_savanna":"Savanna woodland","biome_temperate":"Temperate forest","biome_boreal":"Boreal taiga",
"map_title":"Canopy map","map_hint":"Schematic fragments, sized by area. Click a fragment, or click empty ground to locate the nearest forest.",
"detail_title":"Fragment file","select_hint":"Select a fragment on the map to see its biome, species and trails.",
"area":"Area","canopy":"Canopy cover","elevation":"Elevation","species":"Recorded species","trails":"Trails","protection":"Protection",
"prot_strict":"Strict reserve","prot_managed":"Managed forest","prot_community":"Community forest","prot_restoration":"Under restoration",
"stat_fragments":"Forest fragments","stat_area":"Hectares mapped","stat_species":"Species recorded","stat_trails":"Km of trails",
"stats_title":"Area by biome","results":"fragments match your search","nearest":"Nearest fragment","distance":"map units away",
"footer_note":"ARA 1007 runs only on 127.0.0.1:10070. The catalogue is fictional demonstration data on a schematic map — it does not replace official cartography or environmental agencies."
},
pt:{
"title":"Atlas de Florestas","subtitle":"Um atlas local de fragmentos florestais: biomas, espécies e trilhas num mapa de dossel escuro. Clique num fragmento para ver sua ficha, ou clique em qualquer ponto do mapa para achar o mais próximo.",
"search_ph":"Buscar nome, espécie ou trilha…","all_biomes":"Todos os biomas","biome_rainforest":"Floresta tropical úmida","biome_cloud":"Floresta nebular","biome_mangrove":"Manguezal","biome_savanna":"Cerrado e savana","biome_temperate":"Floresta temperada","biome_boreal":"Taiga boreal",
"map_title":"Mapa do dossel","map_hint":"Fragmentos esquemáticos, dimensionados pela área. Clique num fragmento, ou num ponto vazio para localizar a floresta mais próxima.",
"detail_title":"Ficha do fragmento","select_hint":"Selecione um fragmento no mapa para ver bioma, espécies e trilhas.",
"area":"Área","canopy":"Cobertura do dossel","elevation":"Altitude","species":"Espécies registradas","trails":"Trilhas","protection":"Proteção",
"prot_strict":"Reserva estrita","prot_managed":"Floresta manejada","prot_community":"Floresta comunitária","prot_restoration":"Em restauração",
"stat_fragments":"Fragmentos florestais","stat_area":"Hectares mapeados","stat_species":"Espécies registradas","stat_trails":"Km de trilhas",
"stats_title":"Área por bioma","results":"fragmentos combinam com a busca","nearest":"Fragmento mais próximo","distance":"unidades de mapa de distância",
"footer_note":"O ARA 1007 roda só em 127.0.0.1:10070. O catálogo é dado fictício de demonstração num mapa esquemático — não substitui cartografia oficial nem órgãos ambientais."
},
es:{
"title":"Atlas de Bosques","subtitle":"Un atlas local de fragmentos forestales: biomas, especies y senderos en un mapa oscuro de dosel. Haz clic en un fragmento para ver su ficha, o en cualquier punto del mapa para encontrar el más cercano.",
"search_ph":"Buscar nombre, especie o sendero…","all_biomes":"Todos los biomas","biome_rainforest":"Selva tropical húmeda","biome_cloud":"Bosque nuboso","biome_mangrove":"Manglar","biome_savanna":"Sabana arbolada","biome_temperate":"Bosque templado","biome_boreal":"Taiga boreal",
"map_title":"Mapa del dosel","map_hint":"Fragmentos esquemáticos, dimensionados por área. Haz clic en un fragmento, o en un punto vacío para localizar el bosque más cercano.",
"detail_title":"Ficha del fragmento","select_hint":"Selecciona un fragmento en el mapa para ver su bioma, especies y senderos.",
"area":"Superficie","canopy":"Cobertura del dosel","elevation":"Altitud","species":"Especies registradas","trails":"Senderos","protection":"Protección",
"prot_strict":"Reserva estricta","prot_managed":"Bosque gestionado","prot_community":"Bosque comunitario","prot_restoration":"En restauración",
"stat_fragments":"Fragmentos forestales","stat_area":"Hectáreas cartografiadas","stat_species":"Especies registradas","stat_trails":"Km de senderos",
"stats_title":"Superficie por bioma","results":"fragmentos coinciden con la búsqueda","nearest":"Fragmento más cercano","distance":"unidades de mapa de distancia",
"footer_note":"ARA 1007 funciona solo en 127.0.0.1:10070. El catálogo es un dato ficticio de demostración en un mapa esquemático — no sustituye la cartografía oficial ni a las agencias ambientales."
}
};
const COLORS={rainforest:"rgba(16,185,129,.78)",cloud:"rgba(45,212,191,.72)",mangrove:"rgba(34,211,238,.66)",savanna:"rgba(163,230,53,.62)",temperate:"rgba(52,211,153,.70)",boreal:"rgba(103,232,249,.62)"};
const SHAPES=["58% 42% 55% 45%/48% 58% 42% 52%","42% 58% 44% 56%/56% 44% 58% 42%","64% 36% 48% 52%/44% 62% 38% 56%","38% 62% 58% 42%/60% 40% 56% 44%"];
let lang=localStorage.getItem("ara1007-lang")||"en";
if(!I18N[lang])lang="en";
let all=[],resultIds=new Set(),selected=null,point={x:30,y:40},nearestInfo=null,statsData=[];
const $=id=>document.getElementById(id);
const t=k=>I18N[lang][k]||k;
const fmt=n=>n.toLocaleString(lang==="en"?"en-US":lang==="pt"?"pt-BR":"es-ES");

function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  document.querySelectorAll("[data-i18n]").forEach(el=>el.textContent=t(el.dataset.i18n));
  document.querySelectorAll("[data-i18n-ph]").forEach(el=>el.placeholder=t(el.dataset.i18nPh));
  document.querySelectorAll(".lang button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
  const sel=$("biome"),cur=sel.value||"all";
  sel.innerHTML=["all","rainforest","cloud","mangrove","savanna","temperate","boreal"]
    .map(b=>`<option value="${b}">${b==="all"?t("all_biomes"):t("biome_"+b)}</option>`).join("");
  sel.value=cur;
  renderMap();renderDetail();renderStats();renderLines();
}
function renderMap(){
  const map=$("map");map.innerHTML="";
  all.forEach((f,i)=>{
    const d=document.createElement("button");
    const size=Math.max(56,Math.min(118,Math.sqrt(f.area_ha)/1.35));
    d.className="frag"+(resultIds.has(f.id)?"":" dim")+(selected===f.id?" sel":"");
    d.style.cssText=`left:${f.x}%;top:${f.y}%;width:${size}px;height:${size*0.82}px;background:${COLORS[f.biome]};border-radius:${SHAPES[i%4]}`;
    d.textContent=f.name;d.title=f.name;
    d.onclick=e=>{e.stopPropagation();selected=f.id;renderMap();renderDetail();};
    map.appendChild(d);
  });
  const pin=document.createElement("div");pin.className="pin";
  pin.style.left=point.x+"%";pin.style.top=point.y+"%";map.appendChild(pin);
}
function renderDetail(){
  const f=all.find(x=>x.id===selected),box=$("detail");
  if(!f){box.innerHTML=`<p class="hint">${t("select_hint")}</p>`;return;}
  box.innerHTML=`<span class="pill">${t("biome_"+f.biome)}</span>
  <h3 style="margin:10px 0 0;font-size:26px">${f.name}</h3>
  <div class="rows">
    <div class="row"><span>${t("area")}</span><b>${fmt(f.area_ha)} ha</b></div>
    <div class="row"><span>${t("canopy")}</span><b>${f.canopy_pct}%</b></div>
    <div class="row"><span>${t("elevation")}</span><b>${fmt(f.elevation_m)} m</b></div>
    <div class="row"><span>${t("protection")}</span><b>${t("prot_"+f.protection)}</b></div>
    <div class="row"><span>${t("species")}</span><b>${fmt(f.species_count)}</b></div>
    <div class="row"><span>${t("trails")}</span><b>${f.trail_km.toFixed(1)} km</b></div>
  </div>
  <p class="hint" style="margin-top:14px">${t("species")}</p>
  <ul>${f.species.map(s=>`<li>${s}</li>`).join("")}</ul>
  <p class="hint" style="margin-top:12px">${t("trails")}</p>
  <ul>${f.trails.map(s=>`<li>${s}</li>`).join("")}</ul>`;
}
function renderStats(){
  const max=Math.max(...statsData.map(s=>s.area_ha),1);
  $("stats").innerHTML=statsData.map(s=>
    `<div class="bar"><span>${t("biome_"+s.biome)}</span><div class="track"><div class="fill" style="width:${Math.round(s.area_ha/max*100)}%"></div></div><b>${fmt(s.area_ha)} ha</b></div>`).join("");
}
function renderLines(){
  $("resultsLine").textContent=resultIds.size+" "+t("results");
  $("nearestLine").textContent=nearestInfo
    ?`${t("nearest")}: ${nearestInfo.fragment.name} · ${nearestInfo.distance_map_units.toFixed(1)} ${t("distance")}`:"";
}
async function query(){
  const r=await fetch("/api/atlas",{method:"POST",headers:{"Content-Type":"application/json"},
    body:JSON.stringify({query:$("q").value,biome:$("biome").value||"all",x:point.x,y:point.y})});
  const d=await r.json();
  resultIds=new Set(d.results.map(f=>f.id));
  nearestInfo=d.nearest;
  if(selected&&!resultIds.has(selected))selected=null;
  renderMap();renderDetail();renderLines();
}
async function init(){
  const d=await (await fetch("/api/demo")).json();
  all=d.results;statsData=d.stats_by_biome;nearestInfo=d.nearest;
  resultIds=new Set(all.map(f=>f.id));
  $("kFrag").textContent=fmt(d.totals.fragments);
  $("kArea").textContent=fmt(d.totals.area_ha);
  $("kSpecies").textContent=fmt(d.totals.species_count);
  $("kTrails").textContent=d.totals.trail_km.toFixed(1);
  selected="verde-alto";
  applyLang();
}
document.querySelectorAll(".lang button").forEach(b=>b.onclick=()=>{
  lang=b.dataset.lang;localStorage.setItem("ara1007-lang",lang);applyLang();
});
let timer;$("q").addEventListener("input",()=>{clearTimeout(timer);timer=setTimeout(query,180);});
$("biome").addEventListener("change",query);
$("map").addEventListener("click",e=>{
  const r=$("map").getBoundingClientRect();
  point={x:Math.round((e.clientX-r.left)/r.width*1000)/10,y:Math.round((e.clientY-r.top)/r.height*1000)/10};
  query();
});
init();
</script>
</body>
</html>
"##;

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        ctype,
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1007 Forest Atlas at http://127.0.0.1:{}/", PORTA);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        // Read headers, then any announced body.
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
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
                    if let Some(he) = header_end {
                        if buf.len() >= he + content_length {
                            break;
                        }
                    }
                    if buf.len() > 1_000_000 {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.lines().next().unwrap_or("").split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") | ("GET", "/index.html") => {
                respond(&mut stream, "200 OK", "text/html; charset=utf-8", HTML)
            }
            ("GET", "/api/health") => {
                respond(&mut stream, "200 OK", "application/json", &health_json())
            }
            ("GET", "/api/demo") => {
                respond(&mut stream, "200 OK", "application/json", &demo_json())
            }
            ("POST", "/api/atlas") => {
                let query = get_string(body, "query").unwrap_or_default();
                let biome = get_string(body, "biome").unwrap_or_else(|| "all".to_string());
                let x = get_number(body, "x").unwrap_or(30.0).clamp(0.0, 100.0);
                let y = get_number(body, "y").unwrap_or(40.0).clamp(0.0, 100.0);
                respond(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    &atlas_json(&query, &biome, x, y),
                );
            }
            _ => respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"ok\":false,\"error\":\"not found\"}",
            ),
        }
    }
    Ok(())
}
