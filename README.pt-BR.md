# ARA 1379 — Ateliê de Folclore

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Ao redor da fogueira, cada conto vira projeto.

**Cria projetos inspirados em folclore.** (Rust, coral fogueira / mesa de contação.)

![print](assets/print.png)

## O que faz

Local/private agent: analyzes the JSON you provide, scores each entry, ranks the
results and surfaces explicit warnings (missing consent/provenance/sources/metadata,
depending on the domain). Trilingual interface EN (default) / PT / ES with a visible
selector and saved preference.

## Resultado real da demo

Fixed offline demo (`./bin/ara1379 demo`, reference date 2026-12-17) — average score **72**:

| Item | Pontuação |
|---|---|
| Festa do Boi de Papel | 100 |
| Saci de Barro | 73 |
| Curupira Sonoro | 44 |

![chart](assets/grafico.svg)

## Como rodar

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

## Testes

`make check` runs the test suite (including trilingual EN/PT/ES coverage: same i18n
keys, selector, saved preference, three linked READMEs), regenerates the chart and
diffs it byte-for-byte, and runs the demo and the main command on the example.

## Privacidade

Runs only on `127.0.0.1:13790`. No external network, no CDN, no telemetry,
standard library only, zero dependencies. Your data never leaves your machine.

## Limites honestos

Scores are transparent heuristics over the fields you provide — they do not verify
facts, authenticity, consent or rights in the real world, and do not replace
community consultation, professional archivists/curators, or official records.
Fictional demo data only.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
