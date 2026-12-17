# ARA 1379 — Folklore Atelier

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Around the bonfire, every tale becomes a project.

**Creates projects inspired by folklore.** (Rust, coral bonfire / storytelling table.)

![print](assets/print.png)

## What it does

Local/private agent: analyzes the JSON you provide, scores each entry, ranks the
results and surfaces explicit warnings (missing consent/provenance/sources/metadata,
depending on the domain). Trilingual interface EN (default) / PT / ES with a visible
selector and saved preference.

## Real demo result

Fixed offline demo (`./bin/ara1379 demo`, reference date 2026-12-17) — average score **72**:

| Item | Score |
|---|---|
| Festa do Boi de Papel | 100 |
| Saci de Barro | 73 |
| Curupira Sonoro | 44 |

![chart](assets/grafico.svg)

## Run

```sh
./bin/ara1379 demo
./bin/ara1379 plan exemplo/projetos.json
./bin/ara1379 grafico assets/grafico.svg
./bin/ara1379 serve   # http://127.0.0.1:13790
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1379","porta":13790}`
- `GET /api/demo`
- `POST /api/plan` with the JSON shown in `exemplo/projetos.json`

## Tests

`make check` runs the test suite (including trilingual EN/PT/ES coverage: same i18n
keys, selector, saved preference, three linked READMEs), regenerates the chart and
diffs it byte-for-byte, and runs the demo and the main command on the example.

## Privacy

Runs only on `127.0.0.1:13790`. No external network, no CDN, no telemetry,
standard library only, zero dependencies. Your data never leaves your machine.

## Honest limits

Scores are transparent heuristics over the fields you provide — they do not verify
facts, authenticity, consent or rights in the real world, and do not replace
community consultation, professional archivists/curators, or official records.
Fictional demo data only.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
