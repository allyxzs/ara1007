use ara1007::grafico::grafico_svg;
use ara1007::json::{get_number, get_string};
use ara1007::nucleo::{atlas_json, catalog, demo_json, nearest, search, stats_by_biome, totals, BIOMES};
use ara1007::web::HTML;
use ara1007::{health_json, PORTA};
use std::collections::BTreeSet;

#[test]
fn catalog_is_complete_and_sane() {
    let c = catalog();
    assert_eq!(c.len(), 12);
    let ids: BTreeSet<_> = c.iter().map(|f| f.id).collect();
    assert_eq!(ids.len(), 12, "ids must be unique");
    for f in &c {
        assert!(BIOMES.contains(&f.biome), "unknown biome {}", f.biome);
        assert!(f.area_ha > 0 && f.canopy_pct <= 100);
        assert!((0.0..=100.0).contains(&f.x) && (0.0..=100.0).contains(&f.y));
        assert!(!f.species.is_empty() && !f.trails.is_empty());
    }
    for b in BIOMES {
        assert_eq!(c.iter().filter(|f| f.biome == b).count(), 2, "biome {b}");
    }
}

#[test]
fn search_filters_by_text_and_biome() {
    assert_eq!(search("", "all").len(), 12);
    assert_eq!(search("", "mangrove").len(), 2);
    assert_eq!(search("jaguar", "all").len(), 1);
    assert_eq!(search("JAGUAR", "rainforest")[0].id, "verde-alto");
    assert_eq!(search("jaguar", "boreal").len(), 0);
    // Accent-folded search finds Névoa Azul / Maré Verde.
    assert_eq!(search("nevoa", "all")[0].id, "nevoa-azul");
    assert_eq!(search("mare", "all")[0].id, "mare-verde");
    // Trail names are searchable too.
    assert_eq!(search("boardwalk", "all")[0].id, "mare-verde");
}

#[test]
fn stats_add_up_to_totals() {
    let stats = stats_by_biome();
    assert_eq!(stats.len(), 6);
    let t = totals();
    assert_eq!(stats.iter().map(|s| s.fragments).sum::<usize>(), t.fragments);
    assert_eq!(stats.iter().map(|s| s.area_ha).sum::<u32>(), t.area_ha);
    assert_eq!(
        stats.iter().map(|s| s.species_count).sum::<u32>(),
        t.species_count
    );
    assert_eq!(t.area_ha, 116_470);
    let rain = &stats[0];
    assert_eq!(rain.biome, "rainforest");
    assert!((rain.avg_canopy_pct - 92.5).abs() < 0.001);
}

#[test]
fn nearest_fragment_is_correct() {
    let (f, d) = nearest(22.0, 34.0).unwrap();
    assert_eq!(f.id, "verde-alto");
    assert!(d.abs() < 0.001);
    let (f, d) = nearest(30.0, 40.0).unwrap();
    assert_eq!(f.id, "rio-sombra");
    assert!((d - 8.944).abs() < 0.001);
    let (f, _) = nearest(95.0, 10.0).unwrap();
    assert_eq!(f.id, "lago-gelo");
}

#[test]
fn atlas_and_demo_json_shape() {
    let j = atlas_json("owl", "all", 80.0, 20.0);
    assert!(j.contains("\"ok\":true"));
    assert!(j.contains("\"agente\":\"ara1007\""));
    assert!(j.contains("\"count\":2")); // tawny owl + great grey owl
    assert!(j.contains("\"nearest\""));
    assert!(j.contains("\"stats_by_biome\""));
    assert!(j.contains("not official cartography"));
    let d = demo_json();
    assert!(d.contains("\"count\":12"));
    assert_eq!(d, demo_json(), "demo must be deterministic");
}

#[test]
fn health_contract() {
    assert_eq!(PORTA, 10070);
    assert_eq!(
        health_json(),
        "{\"ok\":true,\"agente\":\"ara1007\",\"porta\":10070}"
    );
}

#[test]
fn grafico_is_deterministic_svg() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.starts_with("<svg"));
    assert!(a.contains("area by biome"));
    for label in ["Rainforest", "Cloud forest", "Mangrove", "Boreal taiga"] {
        assert!(a.contains(label), "missing {label}");
    }
}

#[test]
fn request_json_parsing() {
    let body = r#"{"query":"owl","biome":"boreal","x":80,"y":20.5}"#;
    assert_eq!(get_string(body, "query").unwrap(), "owl");
    assert_eq!(get_string(body, "biome").unwrap(), "boreal");
    assert_eq!(get_number(body, "x").unwrap(), 80.0);
    assert_eq!(get_number(body, "y").unwrap(), 20.5);
    assert!(get_string(body, "missing").is_none());
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    // Dictionaries are written as  en:{ "key":"value", ... },  in the page.
    let start_marker = format!("\n{}:{{", lang);
    let start = HTML
        .find(&start_marker)
        .unwrap_or_else(|| panic!("dictionary {lang} not found"))
        + start_marker.len();
    let rest = &HTML[start..];
    let end = rest.find("\n}").expect("dictionary end");
    let block = &rest[..end];
    let mut keys = BTreeSet::new();
    // Scan for `"key":"` occurrences.
    let bytes = block.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            if let Some(close) = block[i + 1..].find('"') {
                let token = &block[i + 1..i + 1 + close];
                let after = &block[i + 1 + close + 1..];
                if after.starts_with(":\"") {
                    keys.insert(token.to_string());
                }
                i += close + 2;
                continue;
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_ui_has_equivalent_keys() {
    let en = dict_keys("en");
    let pt = dict_keys("pt");
    let es = dict_keys("es");
    assert!(en.len() >= 30, "en keys: {}", en.len());
    assert_eq!(en, pt, "EN and PT dictionary keys differ");
    assert_eq!(en, es, "EN and ES dictionary keys differ");
    for key in ["title", "subtitle", "map_title", "footer_note"] {
        assert!(en.contains(key), "missing key {key}");
    }
    // Selector, persistence, English default.
    assert!(HTML.contains("data-lang=\"en\""));
    assert!(HTML.contains("data-lang=\"pt\""));
    assert!(HTML.contains("data-lang=\"es\""));
    assert!(HTML.contains("localStorage.getItem(\"ara1007-lang\")||\"en\""));
    assert!(HTML.contains("localStorage.setItem(\"ara1007-lang\""));
    assert!(HTML.contains("<html lang=\"en\">"));
}

#[test]
fn three_readmes_exist_and_cross_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{root}/README.md")).expect("README.md");
    let pt = std::fs::read_to_string(format!("{root}/README.pt-BR.md")).expect("README.pt-BR.md");
    let es = std::fs::read_to_string(format!("{root}/README.es.md")).expect("README.es.md");
    for (name, text) in [("en", &en), ("pt", &pt), ("es", &es)] {
        assert!(text.contains("README.md"), "{name} must link README.md");
        assert!(text.contains("README.pt-BR.md"), "{name} must link pt-BR");
        assert!(text.contains("README.es.md"), "{name} must link es");
        assert!(text.contains("assets/demo.gif"), "{name} demo.gif");
        assert!(text.contains("assets/print.png"), "{name} print.png");
        assert!(text.contains("assets/grafico.svg"), "{name} grafico.svg");
        assert!(text.contains("10070"), "{name} port");
    }
}
