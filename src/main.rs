use ara1007::grafico::grafico_svg;
use ara1007::json::{get_number, get_string};
use ara1007::nucleo::{atlas_json, demo_json, stats_by_biome, totals};
use ara1007::{web, VERSAO};
use std::process::ExitCode;

fn lang_arg(args: &[String]) -> String {
    let mut lang = "en".to_string();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" {
            if let Some(v) = args.get(i + 1) {
                if ["en", "pt", "es"].contains(&v.as_str()) {
                    lang = v.clone();
                }
            }
        }
        i += 1;
    }
    lang
}

fn demo(lang: &str) {
    let t = totals();
    let (title, frag, area, species, trails, note) = match lang {
        "pt" => (
            "ARA 1007 · Atlas de Florestas — demonstração determinística",
            "fragmentos",
            "hectares mapeados",
            "espécies registradas",
            "km de trilhas",
            "Dados fictícios de demonstração em mapa esquemático; não substitui cartografia oficial.",
        ),
        "es" => (
            "ARA 1007 · Atlas de Bosques — demostración determinista",
            "fragmentos",
            "hectáreas cartografiadas",
            "especies registradas",
            "km de senderos",
            "Datos ficticios de demostración en un mapa esquemático; no sustituye la cartografía oficial.",
        ),
        _ => (
            "ARA 1007 · Forest Atlas — deterministic demo",
            "fragments",
            "hectares mapped",
            "species recorded",
            "km of trails",
            "Fictional demonstration data on a schematic map; not official cartography.",
        ),
    };
    println!("{}", title);
    println!(
        "{} {} · {} {} · {} {} · {:.1} {}",
        t.fragments,
        frag,
        t.area_ha,
        area,
        t.species_count,
        species,
        t.trail_km_x10 as f64 / 10.0,
        trails
    );
    for s in stats_by_biome() {
        println!(
            "  {:<11} {} {} · {} ha · {:.1} km",
            s.biome,
            s.fragments,
            frag,
            s.area_ha,
            s.trail_km_x10 as f64 / 10.0
        );
    }
    println!("{}", note);
    println!("{}", demo_json());
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "--version" | "-V" | "version" => {
            println!("ara1007 {}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            demo(&lang_arg(&args));
            ExitCode::SUCCESS
        }
        "atlas" => {
            // Optional example/request JSON file: {"query","biome","x","y"}
            let mut query = String::new();
            let mut biome = "all".to_string();
            let (mut x, mut y) = (30.0, 40.0);
            if let Some(path) = args.get(1).filter(|a| !a.starts_with("--")) {
                match std::fs::read_to_string(path) {
                    Ok(body) => {
                        query = get_string(&body, "query").unwrap_or_default();
                        biome = get_string(&body, "biome").unwrap_or_else(|| "all".to_string());
                        x = get_number(&body, "x").unwrap_or(30.0).clamp(0.0, 100.0);
                        y = get_number(&body, "y").unwrap_or(40.0).clamp(0.0, 100.0);
                    }
                    Err(e) => {
                        eprintln!("ara1007: cannot read {}: {}", path, e);
                        return ExitCode::FAILURE;
                    }
                }
            }
            println!("{}", atlas_json(&query, &biome, x, y));
            ExitCode::SUCCESS
        }
        "grafico" => {
            let path = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            match std::fs::write(path, grafico_svg()) {
                Ok(()) => {
                    println!("wrote {}", path);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ara1007: cannot write {}: {}", path, e);
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => match web::serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("ara1007: serve failed: {}", e);
                ExitCode::FAILURE
            }
        },
        _ => {
            println!("ARA 1007 · Forest Atlas (Atlas de Florestas)");
            println!("Usage: ara1007 <demo|atlas [request.json]|grafico [path]|serve|--version> [--lang en|pt|es]");
            println!("Web UI + API on http://127.0.0.1:10070/ (local only)");
            ExitCode::SUCCESS
        }
    }
}
