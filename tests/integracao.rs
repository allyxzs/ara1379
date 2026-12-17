use ara1379::json::parse;
use ara1379::nucleo::{demo, grafico, plan, score_project};
use ara1379::web::PAGINA;
#[test]
fn demo_scores() {
    let d = demo();
    assert_eq!(d.items.len(), 3);
    assert_eq!(d.top, "Festa do Boi de Papel");
    assert_eq!(d.items[0].score, 100);
}
#[test]
fn warnings_consent_and_risk() { assert_eq!(demo().warnings.len(), 2); }
#[test]
fn empty_errors() { assert!(plan(&parse("{\"projects\":[]}").unwrap()).is_err()); }
#[test]
fn score_caps() {
    let v = parse("{\"motifs\":[1,2,3,4,5],\"materials\":[1,2,3,4],\"community_consent\":true,\"risk\":\"low\"}").unwrap();
    assert_eq!(score_project(&v), 100);
}
#[test]
fn grafico_matches_asset() {
    assert_eq!(grafico(), std::fs::read_to_string("assets/grafico.svg").unwrap());
}
#[test]
fn trilingual() {
    for k in ["title", "subtitle", "demoBtn", "runBtn", "inputLabel", "results", "score", "items", "warnings", "footer", "langLabel", "hint", "error", "ready", "average", "top", "count"] {
        assert!(PAGINA.matches(&format!("\"{}\"", k)).count() >= 3, "key {}", k);
    }
    for s in ["id=\"lang\"", "localStorage", "ara1379-lang", "\"en\":", "\"pt\":", "\"es\":"] {
        assert!(PAGINA.contains(s), "{}", s);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let b = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(b.contains(link), "{} {}", f, link);
        }
    }
}
