[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1007 demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1007 logo">

# ARA 1007 · Forest Atlas

**Every forest fragment, one dark canopy map — local, private, trilingual.**

ARA 1007 (Atlas de Florestas) maps forest data and places: a deterministic
catalogue of 12 fictional forest fragments across 6 biomes — tropical
rainforest, cloud forest, mangrove, savanna woodland, temperate forest and
boreal taiga — each with area, canopy cover, elevation, recorded species,
trails, protection status and a schematic position on the map.

## What it does

- **Clickable canopy map**: fragments are organic blobs sized by area and
  coloured by biome; click one for its file card (biome, species, trails).
- **Nearest forest**: click anywhere on the map and the agent finds the
  closest fragment, with the distance in schematic map units.
- **Search & filter**: free text over name, species and trail names
  (accent-folded, so `nevoa` finds Névoa Azul), plus a biome filter.
- **Statistics by biome**: fragments, hectares, species, trail kilometres
  and average canopy cover, summed from the same core the tests verify.
- **Trilingual UI**: English (default), Portuguese and Spanish, with a
  visible EN/PT/ES selector; the preference is saved in `localStorage`.

## Real example

```console
$ ./bin/ara1007 demo
ARA 1007 · Forest Atlas — deterministic demo
12 fragments · 116470 hectares mapped · 7600 species recorded · 344.7 km of trails
  rainforest  2 fragments · 31150 ha · 74.4 km
  cloud       2 fragments · 10400 ha · 42.5 km
  mangrove    2 fragments · 8080 ha · 17.0 km
  savanna     2 fragments · 16950 ha · 49.2 km
  temperate   2 fragments · 12830 ha · 73.8 km
  boreal      2 fragments · 37060 ha · 87.8 km
```

```console
$ ./bin/ara1007 atlas exemplo/atlas.json
{"ok":true,"agente":"ara1007","query":"owl","biome":"all",...,"count":2,...}
```

The example request (`exemplo/atlas.json`) searches for "owl" from the map
point (80, 20) and returns the matching fragments, the nearest one,
per-biome statistics and totals as JSON.

![ARA 1007 interface](assets/print.png)

![Area by biome](assets/grafico.svg)

## Run it

Requires a Rust toolchain (`cargo`); zero external crates, nothing is
downloaded.

```bash
make build     # cargo build --release
make demo      # deterministic demo
make serve     # web UI + API on http://127.0.0.1:10070/
make test      # cargo test
make grafico   # regenerate assets/grafico.svg with the agent itself
make assets    # regenerate print.png/demo.gif (Python + PIL)
make check     # tests + demo + example + chart byte-for-byte diff
```

CLI: `ara1007 demo [--lang en|pt|es]`, `ara1007 atlas [request.json]`,
`ara1007 grafico [path]`, `ara1007 serve`, `ara1007 --version`.

## API (local only, 127.0.0.1:10070)

| Route | Description |
|---|---|
| `GET /` | Trilingual web interface (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1007","porta":10070}` |
| `GET /api/demo` | Full deterministic catalogue, stats and totals |
| `POST /api/atlas` | `{"query":"owl","biome":"all","x":80,"y":20}` → matches, nearest, stats |

## Tests

`cargo test` (see `tests/integracao.rs`) covers the catalogue invariants,
search/filter (including accent folding), per-biome statistics adding up to
the totals, nearest-fragment distances, JSON shapes, the deterministic
chart, the health contract, equivalent EN/PT/ES dictionary keys in the page,
and the three READMEs existing and cross-linking.

## Privacy

Everything runs on your machine. The server binds only to `127.0.0.1:10070`;
there is no CDN, no telemetry, no external network call and no dependency
beyond the Rust standard library. The only stored preference is the UI
language, in your browser's `localStorage`.

## Honest limits

The catalogue is **fictional demonstration data** and the map is schematic
(positions are a 0–100 grid, not geographic coordinates). This agent does
not replace official cartography, environmental agencies, or field surveys;
do not use it for land, conservation or safety decisions.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
