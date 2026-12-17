//! Core of ARA 1007 Forest Atlas.
//! Deterministic, fictional demonstration catalogue of forest fragments.
//! Schematic coordinates are map positions (0..=100), not geographic coordinates.

#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    pub id: &'static str,
    pub name: &'static str,
    pub biome: &'static str, // rainforest | cloud | mangrove | savanna | temperate | boreal
    pub area_ha: u32,
    pub canopy_pct: u32,
    pub elevation_m: i32,
    pub species_count: u32,
    pub species: &'static [&'static str],
    pub trail_km_x10: u32, // tenths of a kilometre, avoids floats in stored data
    pub trails: &'static [&'static str],
    pub x: f64, // schematic map position 0..=100
    pub y: f64,
    pub protection: &'static str, // strict | managed | community | restoration
}

pub const BIOMES: [&str; 6] = [
    "rainforest",
    "cloud",
    "mangrove",
    "savanna",
    "temperate",
    "boreal",
];

pub fn catalog() -> Vec<Fragment> {
    vec![
        Fragment { id:"verde-alto", name:"Verde Alto", biome:"rainforest", area_ha:18400, canopy_pct:94, elevation_m:320, species_count:1280, species:&["kapok","jaguar","scarlet macaw"], trail_km_x10:426, trails:&["Canopy Loop","River Bend Trail"], x:22.0, y:34.0, protection:"strict" },
        Fragment { id:"rio-sombra", name:"Rio Sombra", biome:"rainforest", area_ha:12750, canopy_pct:91, elevation_m:180, species_count:1045, species:&["Brazil nut","tapir","harpy eagle"], trail_km_x10:318, trails:&["Shadow River Path","Old Growth Walk"], x:34.0, y:48.0, protection:"managed" },
        Fragment { id:"nevoa-azul", name:"Névoa Azul", biome:"cloud", area_ha:6420, canopy_pct:88, elevation_m:2140, species_count:860, species:&["tree fern","quetzal","orchid"], trail_km_x10:254, trails:&["Mist Ridge","Waterfall Steps"], x:48.0, y:22.0, protection:"strict" },
        Fragment { id:"alto-bruma", name:"Alto Bruma", biome:"cloud", area_ha:3980, canopy_pct:85, elevation_m:2680, species_count:640, species:&["páramo shrub","spectacled bear","hummingbird"], trail_km_x10:171, trails:&["Cloud Gate Trail","Fern Hollow"], x:58.0, y:30.0, protection:"community" },
        Fragment { id:"mare-verde", name:"Maré Verde", biome:"mangrove", area_ha:5210, canopy_pct:76, elevation_m:4, species_count:390, species:&["red mangrove","manatee","roseate spoonbill"], trail_km_x10:96, trails:&["Boardwalk of Tides","Nursery Channel"], x:14.0, y:66.0, protection:"strict" },
        Fragment { id:"salina-clara", name:"Salina Clara", biome:"mangrove", area_ha:2870, canopy_pct:71, elevation_m:2, species_count:310, species:&["black mangrove","fiddler crab","osprey"], trail_km_x10:74, trails:&["Salt Flat Edge","Heron Watch"], x:26.0, y:78.0, protection:"restoration" },
        Fragment { id:"cerrado-luz", name:"Cerrado Luz", biome:"savanna", area_ha:9340, canopy_pct:48, elevation_m:760, species_count:720, species:&["pequi","maned wolf","seriema"], trail_km_x10:289, trails:&["Golden Grass Trail","Termite Lookout"], x:52.0, y:62.0, protection:"managed" },
        Fragment { id:"campo-aberto", name:"Campo Aberto", biome:"savanna", area_ha:7610, canopy_pct:42, elevation_m:640, species_count:590, species:&["buriti palm","giant anteater","rhea"], trail_km_x10:203, trails:&["Open Sky Path","Buriti Grove Walk"], x:66.0, y:72.0, protection:"community" },
        Fragment { id:"bosque-claro", name:"Bosque Claro", biome:"temperate", area_ha:4680, canopy_pct:82, elevation_m:540, species_count:520, species:&["oak","red fox","tawny owl"], trail_km_x10:337, trails:&["Oak Avenue","Clearing Circuit"], x:72.0, y:38.0, protection:"managed" },
        Fragment { id:"vale-frio", name:"Vale Frio", biome:"temperate", area_ha:8150, canopy_pct:86, elevation_m:890, species_count:610, species:&["beech","lynx","black woodpecker"], trail_km_x10:401, trails:&["Cold Valley Trail","Beech Cathedral"], x:82.0, y:50.0, protection:"strict" },
        Fragment { id:"taiga-norte", name:"Taiga Norte", biome:"boreal", area_ha:22100, canopy_pct:79, elevation_m:410, species_count:340, species:&["Scots pine","moose","great grey owl"], trail_km_x10:512, trails:&["Pine Sea Trail","Frozen Lake Walk"], x:78.0, y:14.0, protection:"strict" },
        Fragment { id:"lago-gelo", name:"Lago Gelo", biome:"boreal", area_ha:14960, canopy_pct:74, elevation_m:360, species_count:295, species:&["spruce","reindeer","Siberian jay"], trail_km_x10:366, trails:&["Ice Lake Shore","Spruce Silence"], x:90.0, y:26.0, protection:"restoration" },
    ]
}

fn norm(s: &str) -> String {
    // Lowercase + fold the few accents present in the fictional names,
    // so "nevoa" finds "Névoa Azul" and "mare" finds "Maré Verde".
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Search by free text (name, species, trail, id) and/or biome key.
/// Empty query + empty/"all" biome returns the whole catalogue, in catalogue order.
pub fn search(query: &str, biome: &str) -> Vec<Fragment> {
    let q = norm(query.trim());
    let b = biome.trim().to_lowercase();
    catalog()
        .into_iter()
        .filter(|f| b.is_empty() || b == "all" || f.biome == b)
        .filter(|f| {
            if q.is_empty() {
                return true;
            }
            norm(f.name).contains(&q)
                || norm(f.id).contains(&q)
                || f.species.iter().any(|s| norm(s).contains(&q))
                || f.trails.iter().any(|t| norm(t).contains(&q))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct BiomeStats {
    pub biome: &'static str,
    pub fragments: usize,
    pub area_ha: u32,
    pub species_count: u32,
    pub trail_km_x10: u32,
    pub avg_canopy_pct: f64,
}

pub fn stats_by_biome() -> Vec<BiomeStats> {
    let all = catalog();
    BIOMES
        .iter()
        .map(|&biome| {
            let fs: Vec<&Fragment> = all.iter().filter(|f| f.biome == biome).collect();
            let n = fs.len();
            BiomeStats {
                biome,
                fragments: n,
                area_ha: fs.iter().map(|f| f.area_ha).sum(),
                species_count: fs.iter().map(|f| f.species_count).sum(),
                trail_km_x10: fs.iter().map(|f| f.trail_km_x10).sum(),
                avg_canopy_pct: if n == 0 {
                    0.0
                } else {
                    fs.iter().map(|f| f.canopy_pct as f64).sum::<f64>() / n as f64
                },
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Totals {
    pub fragments: usize,
    pub area_ha: u32,
    pub species_count: u32,
    pub trail_km_x10: u32,
    pub biomes: usize,
}

pub fn totals() -> Totals {
    let all = catalog();
    Totals {
        fragments: all.len(),
        area_ha: all.iter().map(|f| f.area_ha).sum(),
        species_count: all.iter().map(|f| f.species_count).sum(),
        trail_km_x10: all.iter().map(|f| f.trail_km_x10).sum(),
        biomes: BIOMES.len(),
    }
}

/// Nearest fragment to a schematic map point, with Euclidean distance
/// in map units (0..=100 grid). Ties resolve to catalogue order.
pub fn nearest(x: f64, y: f64) -> Option<(Fragment, f64)> {
    catalog()
        .into_iter()
        .map(|f| {
            let d = ((f.x - x).powi(2) + (f.y - y).powi(2)).sqrt();
            (f, d)
        })
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
}

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn str_array(items: &[&str]) -> String {
    items
        .iter()
        .map(|s| format!("\"{}\"", esc(s)))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn fragment_json(f: &Fragment) -> String {
    format!(
        "{{\"id\":\"{}\",\"name\":\"{}\",\"biome\":\"{}\",\"area_ha\":{},\"canopy_pct\":{},\"elevation_m\":{},\"species_count\":{},\"species\":[{}],\"trail_km\":{:.1},\"trails\":[{}],\"x\":{:.1},\"y\":{:.1},\"protection\":\"{}\"}}",
        esc(f.id), esc(f.name), f.biome, f.area_ha, f.canopy_pct, f.elevation_m,
        f.species_count, str_array(f.species), f.trail_km_x10 as f64 / 10.0,
        str_array(f.trails), f.x, f.y, f.protection
    )
}

pub fn stats_json() -> String {
    stats_by_biome()
        .iter()
        .map(|s| {
            format!(
                "{{\"biome\":\"{}\",\"fragments\":{},\"area_ha\":{},\"species_count\":{},\"trail_km\":{:.1},\"avg_canopy_pct\":{:.1}}}",
                s.biome, s.fragments, s.area_ha, s.species_count,
                s.trail_km_x10 as f64 / 10.0, s.avg_canopy_pct
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn totals_json() -> String {
    let t = totals();
    format!(
        "{{\"fragments\":{},\"area_ha\":{},\"species_count\":{},\"trail_km\":{:.1},\"biomes\":{}}}",
        t.fragments, t.area_ha, t.species_count, t.trail_km_x10 as f64 / 10.0, t.biomes
    )
}

/// Full atlas answer for a query/biome/point — used by CLI, API and demo.
pub fn atlas_json(query: &str, biome: &str, x: f64, y: f64) -> String {
    let results = search(query, biome);
    let items = results
        .iter()
        .map(fragment_json)
        .collect::<Vec<_>>()
        .join(",");
    let near = match nearest(x, y) {
        Some((f, d)) => format!(
            "{{\"fragment\":{},\"distance_map_units\":{:.2}}}",
            fragment_json(&f),
            d
        ),
        None => "null".to_string(),
    };
    format!(
        "{{\"ok\":true,\"agente\":\"ara1007\",\"query\":\"{}\",\"biome\":\"{}\",\"point\":{{\"x\":{:.1},\"y\":{:.1}}},\"count\":{},\"results\":[{}],\"nearest\":{},\"stats_by_biome\":[{}],\"totals\":{},\"note\":\"Fictional demonstration data on a schematic map; not official cartography.\"}}",
        esc(query), esc(biome), x, y, results.len(), items, near, stats_json(), totals_json()
    )
}

pub fn demo_json() -> String {
    // Fixed reference point near the rainforest fragments; fully deterministic.
    atlas_json("", "all", 30.0, 40.0)
}
