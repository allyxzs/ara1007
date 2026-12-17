# Changelog

## 1.0.0 - 2026-12-17

- First release of ARA 1007 Forest Atlas (Atlas de Florestas).
- Deterministic fictional catalogue of 12 forest fragments across 6 biomes,
  with area, canopy cover, elevation, species, trails and schematic map positions.
- Search by name/species/trail (accent-folded), biome filter, per-biome
  statistics and nearest-fragment lookup.
- Trilingual web UI (English default, Portuguese, Spanish) with a dark canopy
  map of clickable fragments; language preference saved in localStorage.
- CLI: `demo`, `atlas [request.json]`, `grafico`, `serve`, `--version`
  (`--lang en|pt|es` for the demo heading).
- Local JSON API on 127.0.0.1:10070. Rust stdlib only, zero external crates.
