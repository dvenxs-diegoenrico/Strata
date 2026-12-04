# STRATA

Para trabajar desde la rama unificada, consulta la [guía de desarrollo](docs/DESARROLLO.md). El [índice de ramas](docs/ramas/README.md) conserva sus documentos y comandos.

## Strata in Rust

The desktop app, WebAssembly build and campaign share the Cargo workspace at the repository root.
Run `cargo run --release --locked` to launch the game or
`cargo test --workspace --locked` to test it.
See [setup and packaging for Windows, macOS and the browser](apps/native/README.md) and the
[migration notes](docs/RUST_MIGRATION.md).

A deterministic world and individual-life simulator: one seed and one command log always produce the same history.

| Part                                        | What it is                                                                                   |
| ------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `docs/DESIGN.md`                            | Game design bible (source of truth; §15 architecture, §17 roadmap)                           |
| `docs/PROGRESS.md`                          | Per-milestone log: what was built, evidence, decisions, open questions                       |
| `docs/ART_BIBLE.md`                         | Visual direction (pixel structure × anime/cartoon cast × editorial UI), §21 viewer contracts |
| `CLAUDE.md`                                 | Engineering rules for the simulation (purity, determinism, ledger, data)                     |
| `packages/sim`, `packages/cli`, `tests/`    | TypeScript simulation core, headless runner, acceptance tests                                |
| `data/economy`, `data/world`, `data/people` | Game content (JSON, Zod-validated)                                                           |
| `tools/art-pipeline`, `data/art`, `assets/` | Python pixel-art pipeline and its output (`ART_PIPELINE_HANDOFF.md`)                         |
| `tools/viewer-3d`                           | Zero-build Three.js HD-2D viewer for the packed art                                          |

## Run it

```bash
pnpm install
pnpm check                                               # typecheck + lint + tests
pnpm sim --seed 42 --years 200 --world life --chronicle  # 200 years of a living world

pip install pillow
python3 tools/art-pipeline/pipeline.py build --root .    # regenerate + validate + pack the art
python3 -m http.server 8000                              # then open http://localhost:8000/tools/viewer-3d/
```

Status: Milestones 1–4 done, Milestone 5 (lifecycle) in progress. Next integration step: a view-export so the viewer shows
real simulation state (`docs/superpowers/specs/2026-12-02-strata-expansion-staging.md`, step D).
