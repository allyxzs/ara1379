use crate::json::{escape, parse, Value};
pub const DEMO_JSON: &str = r#"{"projects": [{"name": "Festa do Boi de Papel", "tradition": "Bumba meu boi", "region": "Maranhão", "motifs": ["boi", "fogueira", "bordado"], "materials": ["papel", "tecido", "madeira"], "community_consent": true, "risk": "low"}, {"name": "Saci de Barro", "tradition": "Saci-Pererê", "region": "Vale do Paraíba", "motifs": ["gorro", "redemoinho"], "materials": ["barro", "palha"], "community_consent": true, "risk": "medium"}, {"name": "Curupira Sonoro", "tradition": "Curupira", "region": "Amazônia", "motifs": ["floresta", "pegadas", "sons"], "materials": ["bambu"], "community_consent": false, "risk": "high"}]}"#;
#[derive(Debug, Clone)]
pub struct Item { pub name: String, pub score: i64, pub detail: String }
#[derive(Debug)]
pub struct Output { pub items: Vec<Item>, pub warnings: Vec<String>, pub average: i64, pub top: String }

pub fn score_project(p: &Value) -> i64 {
    let motifs = p.get("motifs").map(|v| v.as_arr().len()).unwrap_or(0) as i64;
    let materials = p.get("materials").map(|v| v.as_arr().len()).unwrap_or(0) as i64;
    let consent = if p.get("community_consent").map(|v| v.as_bool()).unwrap_or(false) { 25 } else { 0 };
    let risk = match p.get("risk").map(|v| v.as_str()).unwrap_or("") { "low" => 15, "medium" => 8, _ => 0 };
    (motifs * 12).min(36) + (materials * 8).min(24) + consent + risk
}
pub fn plan(input: &Value) -> Result<Output, String> {
    let projects = input.get("projects").map(|v| v.as_arr()).unwrap_or(&[]);
    if projects.is_empty() { return Err("projects is empty".into()); }
    let mut items = Vec::new(); let mut warnings = Vec::new();
    for p in projects {
        let name = p.get("name").map(|v| v.as_str()).unwrap_or("?").to_string();
        let consent = p.get("community_consent").map(|v| v.as_bool()).unwrap_or(false);
        if !consent { warnings.push(format!("{}: no community consent — do not produce until the community agrees", name)); }
        if p.get("risk").map(|v| v.as_str()) == Some("high") { warnings.push(format!("{}: high cultural-appropriation risk", name)); }
        items.push(Item { name, score: score_project(p),
            detail: format!("{} · {}", p.get("tradition").map(|v| v.as_str()).unwrap_or(""), p.get("region").map(|v| v.as_str()).unwrap_or("")) });
    }
    let average = (items.iter().map(|i| i.score).sum::<i64>() as f64 / items.len() as f64).round() as i64;
    let mut ranked = items.clone();
    ranked.sort_by(|x, y| y.score.cmp(&x.score));
    Ok(Output { top: ranked[0].name.clone(), items: ranked, warnings, average })
}
pub fn demo() -> Output { plan(&parse(DEMO_JSON).unwrap()).unwrap() }
pub fn to_json(o: &Output) -> String {
    let items: Vec<String> = o.items.iter().map(|i| format!("{{\"name\":\"{}\",\"score\":{},\"detail\":\"{}\"}}", escape(&i.name), i.score, escape(&i.detail))).collect();
    let warnings: Vec<String> = o.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!("{{\"agent\":\"ara1379\",\"summary\":{{\"count\":{},\"average_score\":{},\"top\":\"{}\"}},\"items\":[{}],\"warnings\":[{}]}}",
        o.items.len(), o.average, escape(&o.top), items.join(","), warnings.join(","))
}
pub fn grafico() -> String {
    let input = parse(DEMO_JSON).unwrap();
    let projects = input.get("projects").unwrap().as_arr();
    let h = 110 + projects.len() * 56;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{}\" viewBox=\"0 0 760 {}\"><rect width=\"100%\" height=\"100%\" fill=\"#1a0f0d\"/><text x=\"30\" y=\"42\" fill=\"#ff7a59\" font-size=\"24\" font-family=\"sans-serif\">ARA 1379 — Folklore Atelier</text>", h, h);
    for (i, p) in projects.iter().enumerate() {
        let score = score_project(p); let y = 70 + i * 56; let w = (score as f64 * 5.2) as i64;
        s += &format!("<text x=\"30\" y=\"{}\" fill=\"#f5f1e8\" font-size=\"15\">{}</text><rect x=\"30\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"#ff7a59\"/><text x=\"{}\" y=\"{}\" fill=\"#fff\" font-size=\"14\">{}</text>",
            y + 18, p.get("name").unwrap().as_str(), y + 26, w, 40 + w, y + 40, score);
    }
    s + "</svg>\n"
}
