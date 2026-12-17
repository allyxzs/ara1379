use ara1379::json::parse;
use ara1379::nucleo::{demo, grafico, plan, to_json};
use ara1379::web::serve;
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" { i += 2; continue; }
        args.push(raw[i].clone()); i += 1;
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1379 1.0.0"),
        Some("demo") => println!("{}", to_json(&demo())),
        Some("plan") => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("missing file"); std::process::exit(2) });
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1) });
            match parse(&text).and_then(|v| plan(&v)) {
                Ok(o) => println!("{}", to_json(&o)),
                Err(e) => { eprintln!("{}", e); std::process::exit(1); }
            }
        }
        Some("grafico") => {
            if let Some(path) = args.get(1) { std::fs::write(path, grafico()).unwrap(); }
            else { print!("{}", grafico()); }
        }
        Some("serve") => serve(),
        Some(other) => { eprintln!("unknown command {}", other); std::process::exit(2); }
        None => println!("usage: ara1379 demo|plan <file>|grafico [path]|serve|--version"),
    }
}
