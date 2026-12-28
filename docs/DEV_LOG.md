# Development log

## 2026-12-28 — v0.6.0 — Repair intake and job cards

- **Scope:** Implement the next job-card slice: customer-owned repair assets, unique job numbers, intake fields and workflow history.
- **Files:** `apps/api/migrations/0003_repair_jobs.sql`, `apps/api/src/models.rs`, `apps/api/src/routes.rs`, `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, version manifests, architecture/data-model/user documentation, `CHANGELOG.md`.
- **Behaviour:** API mode can create/list job cards, record repair assets, validate serial/custom/N/A identifiers, update statuses and retrieve status history. The frontend adds Repair Jobs intake and an Advance action. Customer-owned assets do not affect sale stock.
- **Data/migration impact:** Adds forward migration `0003_repair_jobs.sql`; it preserves existing catalogue, party and stock data. Existing browser-only records are not automatically imported.
- **Verification:** Cargo formatting, clippy, tests, frontend type-check and build passed. Svelte reports existing legacy/deprecation warnings only. Live PostgreSQL migration and concurrent workflow tests remain untested.
- **Assumptions:** This slice records the job foundation and does not yet implement labour, parts, approvals, quotes or invoices.
- **Rollback:** Use a history-preserving Git revert and preserve database backups; roll forward with corrective migrations rather than dropping job history.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-28 — v0.5.0 — Inventory ledger and reservations

- **Scope:** Implement the next Phase 1 inventory slice from the requirements: auditable movements, derived availability and reservation lifecycle.
- **Files:** `apps/api/migrations/0002_inventory_ledger.sql`, `apps/api/src/models.rs`, `apps/api/src/routes.rs`, `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, version manifests, architecture/data-model/user documentation, `CHANGELOG.md`.
- **Behaviour:** API mode can receive stock, calculate on-hand/reserved/available quantities, reserve available stock, release unused reservations and issue stock. Retried receipts/issues with the same idempotency key do not duplicate movement rows. The UI loads on-hand stock and exposes Receive.
- **Data/migration impact:** Adds forward migration `0002_inventory_ledger.sql`; it does not rewrite or delete existing product/party data. Existing browser-local quantities are not automatically imported into the ledger.
- **Verification:** Cargo formatting, clippy, tests, frontend type-check and build passed. Live PostgreSQL migration and concurrent transaction tests remain untested because Docker/`psql` are unavailable.
- **Assumptions:** This slice supports bulk quantities and records a location label. Serialised units, stocktakes, multi-location transfers and job-linked reservations are intentionally staged for later slices.
- **Rollback:** Preserve database backups and use a history-preserving Git revert; do not drop the ledger tables in production. Roll forward with corrective migrations.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-28 — v0.4.0 — PostgreSQL catalogue and contacts persistence

- **Scope:** Replace the add-only browser workflow with a first backend persistence slice for catalogue products and shared customer/supplier parties.
- **Files:** `Cargo.toml`, `Cargo.lock`, `apps/api/`, `apps/frontend/src/App.svelte`, `apps/frontend/src/lib/api.ts`, `apps/frontend/src/vite-env.d.ts`, `apps/frontend/src/app.css`, `.env.example`, `infra/docker-compose.yml`, `README.md`, `docs/ARCHITECTURE.md`, `docs/DATA_MODEL.md`, `docs/USER_GUIDE.md`, `CHANGELOG.md`.
- **Behaviour:** Products and contacts can be listed, opened in the edit form, updated and archive-removed. With `VITE_API_BASE_URL`, the frontend uses the Rust API; without it, the existing browser-local test fallback remains available.
- **Data/migration impact:** Adds PostgreSQL migration `0001_foundation.sql` for parties, party roles, products and product suppliers. No existing browser-local data is deleted or automatically migrated; a controlled import is still required later.
- **Verification:** `cargo check --workspace` passed and `npm run check` passed with Svelte deprecation warnings only. Full clippy/test/build and live PostgreSQL migration/API smoke checks remain to be run before release.
- **Assumptions:** This is the smallest useful backend vertical slice covering catalogue/contact persistence. The API is development-only and unauthenticated until the security/connected-operation slice.
- **Rollback:** Use a history-preserving Git revert. For database rollback, take a verified backup first; this release has no destructive down migration, so preserve the migration and roll forward with corrective migrations.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-22 — v0.3.1 — GitHub Pages deployment

- **Scope:** Publish the static first-version frontend to GitHub Pages for browser testing.
- **Files:** `.github/workflows/deploy-pages.yml`, `Cargo.toml`, `Cargo.lock`, `crates/domain/src/lib.rs`, `apps/frontend/package.json`, `apps/frontend/package-lock.json`, `CHANGELOG.md`.
- **Behaviour:** Pushes to `phase1-foundation` build the frontend with npm and deploy `apps/frontend/dist` using the official Pages actions.
- **Data/migration impact:** None. The deployed app still stores test records only in each browser's local storage.
- **Verification:** Local Rust and frontend checks/build passed. Remote Actions run and live URL are to be verified after pushing the workflow.
- **Rollback:** Revert the deployment workflow commit or disable the Pages workflow; no data rollback is required.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** Expected URL `https://github.com/Sebba1976/Real-Management/releases/tag/v0.3.1`; Pages URL `https://sebba1976.github.io/Real-Management/`.

## 2026-12-22 — v0.3.0 — First usable local workflow

- **Scope:** Turn the foundation status page into a local catalogue and contacts workspace suitable for initial testing.
- **Files:** `apps/frontend/src/App.svelte`, `apps/frontend/src/app.css`, `Cargo.toml`, `Cargo.lock`, `crates/domain/src/lib.rs`, `apps/frontend/package.json`, `apps/frontend/package-lock.json`, `CHANGELOG.md`.
- **Behaviour:** Users can add/search/remove products and customer/supplier contacts. Product SKU duplicates are rejected, required names are validated, AUD catalogue value is calculated, and records persist in browser local storage.
- **Data/migration impact:** Browser-only storage keys `real-management.products.v1` and `real-management.contacts.v1` are created by the frontend. No server database or migration is involved.
- **Verification:** Rust formatting, clippy and tests passed. `npm ci`, `npm run check` and `npm run build` passed; Svelte reported deprecation warnings for legacy syntax but no errors. HTTP serving was started locally. Browser-control interaction could not be repeated after the server restart because the shared browser endpoint became unavailable.
- **Assumptions:** This is a local test slice, not production inventory/accounting storage. Data must later migrate into the authoritative Rust/SQL persistence layer.
- **Rollback:** Revert the release commit; local browser storage can be cleared manually if test data must be removed.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** Expected URL `https://github.com/Sebba1976/Real-Management/releases/tag/v0.3.0`; publication must be verified separately.

## 2026-12-22 — v0.2.1 — Local build asset path fix

- **Scope:** Make the built frontend render when `dist/index.html` is opened directly from a local file URL.
- **Files:** `apps/frontend/vite.config.ts`, `apps/frontend/package.json`, `apps/frontend/package-lock.json`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`.
- **Rationale:** The default root-relative Vite asset URLs resolved to `file:///F:/assets/...` and were blocked, producing a white screen in the local preview.
- **Behaviour:** Vite now emits relative asset URLs (`./assets/...`), preserving normal browser hosting while supporting packaged/local index files.
- **Migration/data impact:** None; no database or stored data exists.
- **Verification:** `npm ci`, `npm run check`, `npm run build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` passed. The shared local file browser page rendered successfully without failed asset requests.
- **Rollback:** Revert the release commit; no data rollback is required.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** Expected URL `https://github.com/Sebba1976/Real-Management/releases/tag/v0.2.1`; publication must be verified separately.

## 2026-12-22 — v0.2.0 — Phase 1 foundation started

- **Scope:** Establish the initial Rust workspace/domain boundary and shared Svelte/Vite frontend shell.
- **Files:** `Cargo.toml`, `crates/domain/`, `apps/frontend/`, `.gitignore`, `README.md`, `docs/ARCHITECTURE.md`, `docs/DATA_MODEL.md`, `docs/USER_GUIDE.md`, `CHANGELOG.md`.
- **Rationale:** The repository previously contained only product and engineering requirements. A small build-oriented foundation is required before vertical business slices can be added safely.
- **Behaviour:** The frontend renders a non-mutating foundation status page. The domain crate records the explicit initial weighted-average policy for interchangeable stock and keeps specific identification available for tracked units.
- **Migration/data impact:** No database, migration or production data exists; no data migration is required.
- **Verification:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` passed. `npm ci`, `npm run check` and `npm run build` passed for the frontend; the check reported 0 errors and 0 warnings and the build produced `apps/frontend/dist`. Windows, browser and Android runtime smoke tests remain untested. GitHub CLI is not installed, and the initial sandboxed `git fetch` could not write `.git/FETCH_HEAD`.
- **Assumptions:** Version `0.2.0` is the next unused backwards-compatible foundation release after `v0.1.0`. The API, persistence, synchronisation and Tauri wrapper will be introduced in subsequent targeted slices.
- **Rollback:** Use a history-preserving revert of the release commit. No database rollback is needed.
- **DOCX:** `docs/DEV_LOG.docx` export is pending because no document-generation workflow is present in the repository.
- **Release:** To be filled after commit, tag, push and GitHub Release verification.

