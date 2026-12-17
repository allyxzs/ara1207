use ara1207::json::parse;
use ara1207::nucleo::{demo, grafico_svg, report};
use std::process::ExitCode;
fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut skip = false;
    for a in raw {
        if skip { skip = false; continue; }
        if a == "--lang" { skip = true; continue; }
        args.push(a);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1207 1.0.0"),
        "demo" => println!("{}", demo().to_json()),
        "report" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1207 report <metrics.json>"); return ExitCode::from(2);
            };
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t, Err(e) => { eprintln!("{e}"); return ExitCode::from(2); }
            };
            match parse(&text).and_then(|v| report(&v)) {
                Ok(v) => println!("{}", v.to_json()),
                Err(e) => { eprintln!("{e}"); return ExitCode::from(2); }
            }
        }
        "grafico" => {
            if let Some(path) = args.get(1) {
                if let Err(e) = std::fs::write(path, grafico_svg()) {
                    eprintln!("{e}"); return ExitCode::from(2);
                }
            } else { print!("{}", grafico_svg()); }
        }
        "serve" => if let Err(e) = ara1207::web::serve() {
            eprintln!("{e}"); return ExitCode::from(2);
        },
        other => { eprintln!("unknown command: {other}"); return ExitCode::from(2); }
    }
    ExitCode::SUCCESS
}
