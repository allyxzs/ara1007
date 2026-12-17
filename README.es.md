[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1007 demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1007 logo">

# ARA 1007 · Atlas de Bosques

**Cada fragmento forestal, un mapa oscuro de dosel — local, privado, trilingüe.**

ARA 1007 (Forest Atlas) cartografía datos y lugares de bosques: un catálogo
determinista de 12 fragmentos forestales ficticios en 6 biomas — selva
tropical húmeda, bosque nuboso, manglar, sabana arbolada, bosque templado y
taiga boreal — cada uno con superficie, cobertura del dosel, altitud,
especies registradas, senderos, estado de protección y posición esquemática
en el mapa.

## Qué hace

- **Mapa del dosel clicable**: los fragmentos son manchas orgánicas
  dimensionadas por superficie y coloreadas por bioma; haz clic en uno para
  ver su ficha (bioma, especies, senderos).
- **Bosque más cercano**: haz clic en cualquier punto del mapa y el agente
  encuentra el fragmento más cercano, con la distancia en unidades del mapa.
- **Búsqueda y filtro**: texto libre sobre nombre, especies y senderos
  (también sin acentos: `nevoa` encuentra Névoa Azul), más filtro por bioma.
- **Estadísticas por bioma**: fragmentos, hectáreas, especies, kilómetros de
  senderos y cobertura media del dosel, sumados desde el mismo núcleo que
  verifican las pruebas.
- **Interfaz trilingüe**: inglés (predeterminado), portugués y español, con
  selector EN/PT/ES visible; la preferencia se guarda en `localStorage`.

## Ejemplo real

```console
$ ./bin/ara1007 demo --lang es
ARA 1007 · Atlas de Bosques — demostración determinista
12 fragmentos · 116470 hectáreas cartografiadas · 7600 especies registradas · 344.7 km de senderos
```

```console
$ ./bin/ara1007 atlas exemplo/atlas.json
{"ok":true,"agente":"ara1007","query":"owl","biome":"all",...,"count":2,...}
```

La petición de ejemplo (`exemplo/atlas.json`) busca "owl" desde el punto
(80, 20) del mapa y devuelve los fragmentos coincidentes, el más cercano,
las estadísticas por bioma y los totales en JSON.

![Interfaz de ARA 1007](assets/print.png)

![Superficie por bioma](assets/grafico.svg)

## Cómo ejecutarlo

Requiere la toolchain de Rust (`cargo`); cero crates externas, no se descarga nada.

```bash
make build     # cargo build --release
make demo      # demostración determinista
make serve     # interfaz web + API en http://127.0.0.1:10070/
make test      # cargo test
make grafico   # regenera assets/grafico.svg con el propio agente
make assets    # regenera print.png/demo.gif (Python + PIL)
make check     # pruebas + demo + ejemplo + diff del gráfico byte a byte
```

CLI: `ara1007 demo [--lang en|pt|es]`, `ara1007 atlas [peticion.json]`,
`ara1007 grafico [ruta]`, `ara1007 serve`, `ara1007 --version`.

## API (solo local, 127.0.0.1:10070)

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1007","porta":10070}` |
| `GET /api/demo` | Catálogo determinista completo, estadísticas y totales |
| `POST /api/atlas` | `{"query":"owl","biome":"all","x":80,"y":20}` → coincidencias, más cercano, estadísticas |

## Pruebas

`cargo test` (ver `tests/integracao.rs`) cubre los invariantes del catálogo,
la búsqueda/filtro (incluida la búsqueda sin acentos), las estadísticas por
bioma sumando los totales, las distancias del fragmento más cercano, los
formatos JSON, el gráfico determinista, el contrato de health, las claves
equivalentes de los diccionarios EN/PT/ES de la página y los tres README
existiendo y enlazándose entre sí.

## Privacidad

Todo funciona en tu máquina. El servidor escucha solo en `127.0.0.1:10070`;
sin CDN, sin telemetría, sin llamadas de red externas y sin dependencias más
allá de la biblioteca estándar de Rust. La única preferencia guardada es el
idioma de la interfaz, en el `localStorage` del navegador.

## Límites honestos

El catálogo es un **dato ficticio de demostración** y el mapa es esquemático
(las posiciones son una cuadrícula 0–100, no coordenadas geográficas). Este
agente no sustituye la cartografía oficial, las agencias ambientales ni los
estudios de campo; no lo uses para decisiones de tierra, conservación o seguridad.

## Licencia

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
