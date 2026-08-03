# Development

## Toolchain

- Rust stable (edition 2024; minimum version declared in `Cargo.toml`)
- Node.js LTS and pnpm 11
- Native Tauri prerequisites for the host operating system

Install dependencies with `pnpm install --frozen-lockfile`. Use `pnpm dev` for the browser-only presentation fixture and `pnpm tauri:dev` for the actual monitoring runtime. The browser fixture is guarded by `import.meta.env.DEV`; a production web build outside Tauri fails closed instead of inventing device data.

## Quality commands

```bash
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm build
pnpm tauri:build
```

Network probe tests use local fixtures only. Unit and CI tests must not depend on public internet availability.

## Adding a diagnosis

Add the enum variant, evidence rule, plain-language summary, recommendations, and confidence logic in `zodyark-diagnostics`. Add a synthetic snapshot test that proves both the positive rule and a nearby case that must not trigger it. Diagnoses must remain deterministic and keep observed facts separate from inferred causes.

## Adding router support

Follow [docs/router-adapters.md](docs/router-adapters.md). Never add a named hardware capability without sanitized real-device fixtures and a recorded verification date.

## Schema changes

Add a numbered SQLx migration. Do not edit an applied migration. Run storage tests and verify both a new database and an upgraded fixture database.
