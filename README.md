# Real Management

Real Management is a cross-platform business application for inventory, customers and suppliers, repair jobs, purchasing, sales and invoicing. It is being built around a shared Rust domain and a responsive TypeScript/Svelte frontend for browser, Windows and Android deployments.

## Phase 1 foundation and persistence slice

The first usable slice establishes the repository boundaries and a browser-renderable local workspace:

- `crates/domain` contains platform-neutral business primitives.
- `apps/frontend` contains the shared Svelte/Vite UI, dashboard, catalogue and contacts workflows.
- `apps/api` provides a versioned Axum/Tokio JSON API backed by PostgreSQL migrations.
- Products and shared customer/supplier parties can be listed, created, edited and archive-removed. Supplier-specific product costs and item numbers have a database boundary ready for purchasing.
- The frontend uses the API when `VITE_API_BASE_URL` is set and keeps a local browser fallback for the static GitHub Pages test site.
- The Windows installer includes a local SQLite authority for products, contacts, stock receipts, repair intake, business identity settings and draft purchase orders. Goods receipt, invoices and synchronisation remain later vertical slices.

## Development prerequisites

- Stable Rust toolchain (for the workspace and future API/Tauri crates).
- Node.js 20+ and npm for the frontend.
- PostgreSQL 16+ for the API, or Docker Desktop to run `infra/docker-compose.yml`.
- Windows desktop packaging requires WebView2, Microsoft C++ Build Tools, the MSVC Rust target and the Tauri CLI dependencies in `apps/desktop-mobile`.

## Checks

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd apps/frontend
npm ci
npm run check
npm run build

# In another terminal, after PostgreSQL is running:
$env:DATABASE_URL = "postgres://real_management:real_management@127.0.0.1:5432/real_management"
cargo run -p real-management-api

# Build the Windows installer from the repository root:
cd ../desktop-mobile
npm ci
npm run build
```

The installer packages the shared frontend and a Rust/SQLite local authority. It can run the current catalogue, contacts, stock receipt, reservation/release/issue, repair-job and draft purchasing workflows without PostgreSQL. The local database is created and migrated automatically in the Tauri application-data directory as `real-management.sqlite`; an existing database from the previous app-local-data location is copied forward once without overwriting a newer workspace. Connected API mode remains available when `VITE_API_BASE_URL` is configured.

The installed desktop app includes Settings → Software updates. The update checker reads the latest public GitHub Release, compares its semantic version with the running app and prefers the MSI asset for an in-place update, falling back to the NSIS EXE only when no MSI is published. It does not silently install or replace the application.

Inventory supports product photos and a company logo in Settings. Jobs includes a separate Internal refurbishment workflow for business-owned second-hand stock; it is distinct from customer-owned repair jobs and does not create a customer asset.

When the installed app starts for the first time, open Settings to enter the business name, legal/trading name, ABN, contact details, currency, timezone and default tax settings. These settings are stored locally with the SQLite workspace and are not yet synchronised to PostgreSQL.

The authoritative architecture, data-model boundaries and current verification state are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), [`docs/DATA_MODEL.md`](docs/DATA_MODEL.md) and [`docs/DEV_LOG.md`](docs/DEV_LOG.md).

