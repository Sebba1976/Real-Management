# Real Management

Real Management is a cross-platform business application for inventory, customers and suppliers, repair jobs, purchasing, sales and invoicing. It is being built around a shared Rust domain and a responsive TypeScript/Svelte frontend for browser, Windows and Android deployments.

## Phase 1 foundation

The first usable slice establishes the repository boundaries and a browser-renderable local workspace:

- `crates/domain` contains platform-neutral business primitives.
- `apps/frontend` contains the shared Svelte/Vite UI, dashboard, catalogue and contacts workflows.
- Products and customer/supplier contacts can be created, searched and removed; test records persist in browser local storage.
- The API, persistence, synchronisation and Tauri wrapper remain planned boundaries; no production data model or migration exists yet.

## Development prerequisites

- Stable Rust toolchain (for the workspace and future API/Tauri crates).
- Node.js 20+ and npm for the frontend.
- Tauri 2 prerequisites will be documented when the native wrapper is introduced.

## Checks

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd apps/frontend
npm ci
npm run check
npm run build
```

The authoritative architecture, data-model boundaries and current verification state are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), [`docs/DATA_MODEL.md`](docs/DATA_MODEL.md) and [`docs/DEV_LOG.md`](docs/DEV_LOG.md).

