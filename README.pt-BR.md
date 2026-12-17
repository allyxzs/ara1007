[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1007 demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1007 logo">

# ARA 1007 · Atlas de Florestas

**Cada fragmento florestal, um mapa de dossel escuro — local, privado, trilíngue.**

O ARA 1007 (Forest Atlas) mapeia dados e lugares de florestas: um catálogo
determinístico de 12 fragmentos florestais fictícios em 6 biomas — floresta
tropical úmida, floresta nebular, manguezal, cerrado e savana, floresta
temperada e taiga boreal — cada um com área, cobertura do dossel, altitude,
espécies registradas, trilhas, status de proteção e posição esquemática no mapa.

## O que ele faz

- **Mapa do dossel clicável**: os fragmentos são manchas orgânicas
  dimensionadas pela área e coloridas por bioma; clique num deles para ver
  a ficha (bioma, espécies, trilhas).
- **Floresta mais próxima**: clique em qualquer ponto do mapa e o agente
  encontra o fragmento mais próximo, com a distância em unidades do mapa.
- **Busca e filtro**: texto livre sobre nome, espécies e trilhas (sem
  acento também funciona: `nevoa` encontra Névoa Azul), mais filtro por bioma.
- **Estatísticas por bioma**: fragmentos, hectares, espécies, quilômetros de
  trilhas e cobertura média do dossel, somados do mesmo núcleo que os testes verificam.
- **Interface trilíngue**: inglês (padrão), português e espanhol, com
  seletor EN/PT/ES visível; a preferência fica salva no `localStorage`.

## Exemplo real

```console
$ ./bin/ara1007 demo --lang pt
ARA 1007 · Atlas de Florestas — demonstração determinística
12 fragmentos · 116470 hectares mapeados · 7600 espécies registradas · 344.7 km de trilhas
```

```console
$ ./bin/ara1007 atlas exemplo/atlas.json
{"ok":true,"agente":"ara1007","query":"owl","biome":"all",...,"count":2,...}
```

A requisição de exemplo (`exemplo/atlas.json`) busca "owl" a partir do ponto
(80, 20) do mapa e devolve os fragmentos que combinam, o mais próximo, as
estatísticas por bioma e os totais em JSON.

![Interface do ARA 1007](assets/print.png)

![Área por bioma](assets/grafico.svg)

## Como rodar

Requer a toolchain Rust (`cargo`); zero crates externas, nada é baixado.

```bash
make build     # cargo build --release
make demo      # demonstração determinística
make serve     # interface web + API em http://127.0.0.1:10070/
make test      # cargo test
make grafico   # regenera assets/grafico.svg com o próprio agente
make assets    # regenera print.png/demo.gif (Python + PIL)
make check     # testes + demo + exemplo + diff do gráfico byte a byte
```

CLI: `ara1007 demo [--lang en|pt|es]`, `ara1007 atlas [requisicao.json]`,
`ara1007 grafico [caminho]`, `ara1007 serve`, `ara1007 --version`.

## API (só local, 127.0.0.1:10070)

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1007","porta":10070}` |
| `GET /api/demo` | Catálogo determinístico completo, estatísticas e totais |
| `POST /api/atlas` | `{"query":"owl","biome":"all","x":80,"y":20}` → resultados, mais próximo, estatísticas |

## Testes

`cargo test` (veja `tests/integracao.rs`) cobre os invariantes do catálogo,
busca/filtro (incluindo busca sem acento), estatísticas por bioma somando os
totais, distâncias do fragmento mais próximo, formatos JSON, o gráfico
determinístico, o contrato de health, as chaves equivalentes dos dicionários
EN/PT/ES da página e os três READMEs existindo e se linkando.

## Privacidade

Tudo roda na sua máquina. O servidor escuta só em `127.0.0.1:10070`; sem CDN,
sem telemetria, sem chamada de rede externa e sem dependência além da
biblioteca padrão do Rust. A única preferência guardada é o idioma da
interface, no `localStorage` do navegador.

## Limites honestos

O catálogo é **dado fictício de demonstração** e o mapa é esquemático (as
posições são uma grade 0–100, não coordenadas geográficas). Este agente não
substitui cartografia oficial, órgãos ambientais nem levantamentos de campo;
não use para decisões fundiárias, de conservação ou de segurança.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
