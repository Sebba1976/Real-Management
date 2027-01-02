# Development log

## 2027-01-02 — v0.18.0 — Responsive inventory and MSI updates

- **Scope:** Remove inventory horizontal overflow, simplify row actions and make the Windows update package use MSI in-place upgrades.
- **Files:** `apps/frontend/src/App.svelte`, `apps/frontend/src/app.css`, `apps/desktop-mobile/src-tauri/tauri.conf.json`, version manifests and release documentation.
- **Behaviour:** Inventory columns collapse at narrower supported widths, Edit remains immediately available, other actions use a dropdown, and future releases publish MSI only.
- **Data/migration impact:** None. The installer target change does not move or delete the SQLite workspace in application data.
- **Verification:** Frontend, Rust and Windows MSI checks are rerun. Interactive installer replacement and responsive UI testing on a real installed app remain untested.
- **Rollback:** Revert the release commit; retain the application-data database and restore from a verified backup if needed.

## 2027-01-02 — v0.17.0 — Product photo gallery

- **Scope:** Expand product photos to a six-image gallery while retaining the existing primary-photo thumbnail.
- **Files:** `apps/frontend/src/App.svelte`, `apps/frontend/src/app.css`, `apps/api/src/routes.rs`, `apps/desktop-mobile/src-tauri/src/local.rs`, version manifests and release documentation.
- **Behaviour:** New selections accumulate up to six photos, saved photos load when editing a product, and both local and API authorities reject a seventh photo.
- **Data/migration impact:** None. Existing photo records are preserved; the limit is enforced on future additions.
- **Verification:** Frontend, Rust and Windows packaging checks are rerun for this feature. Interactive installed-app gallery testing remains untested.
- **Rollback:** Revert the release commit; no database rollback is required.

## 2027-01-02 — v0.16.2 — Desktop IPC argument audit

- **Scope:** Rebuild the standalone desktop bundle after auditing direct Tauri command argument names.
- **Files:** `apps/frontend/src/lib/api.ts`, version manifests and release documentation.
- **Behaviour:** Product-photo calls remain on the required `productId` argument; reservation release now sends `reservationId` instead of the stale snake_case key.
- **Data/migration impact:** None. Existing products, photos, reservations and SQLite data are preserved.
- **Verification:** Frontend, Rust and Windows packaging checks are rerun for this patch. Interactive installed-app verification remains untested.
- **Rollback:** Revert the patch release; no database rollback is required.

## 2027-01-02 — v0.16.1 — Product photo IPC fix

- **Scope:** Correct the desktop IPC argument name reported by the local product-photo command.
- **Files:** `apps/frontend/src/lib/api.ts`, version manifests and release documentation.
- **Behaviour:** Product photo list/add calls now send `productId`, matching Tauri's camelCase command argument conversion from Rust's `product_id` parameter.
- **Data/migration impact:** None. Existing products, photos and SQLite data are preserved.
- **Verification:** Frontend, Rust and Windows packaging checks are rerun for this patch. Interactive installed-app verification remains untested.
- **Rollback:** Revert the patch release; no database rollback is required.

## 2027-01-02 — v0.16.0 — Safe Windows updates and workspace preservation

- **Scope:** Prevent the update flow from selecting the uninstall-oriented EXE when an MSI is available and protect the standalone workspace during installer replacement.
- **Files:** `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, `apps/frontend/src/lib/help.ts`, `apps/desktop-mobile/src-tauri/src/lib.rs`, version manifests, README and operational documentation.
- **Behaviour:** GitHub release assets are now selected MSI-first, with NSIS as a fallback only when no MSI exists. The SQLite file now lives in Tauri application data. On first launch after this release, an existing database in the old app-local-data location is copied once without overwriting a newer database; `-wal` and `-shm` sidecars are copied when present.
- **Data/migration impact:** No SQL schema migration. Existing data is preserved when the legacy database remains on disk. If an earlier uninstaller already deleted that database, this code cannot recover it; restore from a backup if available.
- **Verification:** Record frontend, Rust, installer and release checks below. Interactive installer replacement and recovery from a real legacy workspace remain untested in this environment.
- **Rollback:** Revert the release commit; retain the new application-data database and restore from a verified backup if needed. Do not delete either workspace location during rollback.

## 2027-01-02 — v0.15.0 — Inventory movement history

- **Scope:** Continue the inventory phase with an auditable stock-ledger drill-down.
- **Files:** `apps/api/src/routes.rs`, `apps/desktop-mobile/src-tauri/src/local.rs`, `apps/desktop-mobile/src-tauri/src/lib.rs`, `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, `apps/frontend/src/app.css`, version manifests and release documentation.
- **Behaviour:** Inventory rows now expose History. The desktop and API paths return stock movements newest-first with movement type, signed quantity, location, source reference and UTC timestamp. The view is read-only so ledger integrity is retained.
- **Data/migration impact:** None. This slice reads the existing `stock_movements` table and does not alter or delete records.
- **Verification:** Frontend check/build, Rust format, Clippy, workspace tests and desktop compile passed. Interactive installed-app testing and live PostgreSQL integration remain untested.
- **Assumptions:** The current local ledger remains the authority for standalone mode; stock adjustment, stocktake, serial units and multi-location enforcement remain later slices.
- **Rollback:** Revert the release commit; no database rollback is required.

## 2027-01-02 — v0.14.0 — Help, release actions and What's new

- **Scope:** Make release links usable in the Windows desktop shell and add concise in-app guidance without cluttering the main workspace.
- **Files:** `apps/frontend/src/App.svelte`, `apps/frontend/src/lib/help.ts`, `apps/frontend/src/app.css`, Tauri opener dependency/capability, version manifests and release documentation.
- **Behaviour:** Settings now contains an offline Help and task guide. The fixed What's new? button opens a release summary. Release and installer actions use Tauri's opener plugin in the desktop app and `window.open` in browsers. Install update opens the official installer and does not silently replace the app.
- **Data/migration impact:** None. Existing SQLite records, settings and media are preserved.
- **Verification:** Record frontend, Rust and installer checks below after the release build. Interactive installed-app link testing remains required.
- **Assumptions:** Windows will use the system browser/download handler for GitHub URLs and the user will close the app before running an installer.
- **Rollback:** Use a history-preserving Git revert; no database rollback is required.

## 2027-01-02 — v0.13.0 — Refurbishment jobs and business media

- **Scope:** Add internal job cards for second-hand catalogue stock requiring repairs before sale, product photos and company logo configuration.
- **Files:** New SQLite/PostgreSQL migration `0005_refurbishment_media.sql`, Rust local commands, API models/routes, shared frontend API, inventory/jobs/settings UI, version manifests and documentation.
- **Behaviour:** Internal jobs use separate `REF-######` numbers and statuses and link to products, never customer repair assets. Product photos accept JPEG/PNG/WebP data URLs with size validation; company logo is stored in business settings and shown in the sidebar.
- **Data/migration impact:** Forward-only migrations add product photo metadata, refurbishment jobs and the local logo column. Existing product, customer, stock and customer-job records are preserved.
- **Verification:** Frontend type-check passed with 0 errors; API and desktop Rust checks passed. Full clippy/test/package/release verification remains pending.
- **Assumptions:** Desktop-first media storage uses validated SQLite data URLs. Connected production deployments should use protected object storage before publication workflows are enabled.
- **Rollback:** Revert the release commit and restore from a verified database backup if a migration rollback is required; do not destructively downgrade schema.

## 2027-01-02 — v0.12.0 — Desktop update checker

- **Scope:** Add a safe in-app check for published repository releases while retaining a future path to a signed native updater.
- **Files:** `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, `apps/frontend/vite.config.ts`, version manifests, README, architecture, user guide and release documentation.
- **Behaviour:** Settings → Software updates queries `https://api.github.com/repos/Sebba1976/Real-Management/releases/latest`, compares semantic versions, and links to the release and available Windows installer. No automatic download, execution or replacement occurs.
- **Data/migration impact:** None. The checker is read-only and does not alter SQLite, PostgreSQL or browser records.
- **Verification:** Frontend `svelte-check` passed with 0 errors and the existing Svelte deprecation warnings. Production build, Rust checks, Windows packaging and release verification remain pending.
- **Assumptions:** GitHub Releases remain public and accessible to the client. Signed Tauri updater metadata, signature keys, rollback and staged rollout are intentionally deferred.
- **Rollback:** Revert the release commit; no data rollback is required because this change has no migration.

## 2027-01-01 — v0.11.0 — Desktop inventory allocation

- **Scope:** Prioritise the Windows/Tauri standalone workflow while preserving the shared API and future connected deployment boundary.
- **Files:** `apps/desktop-mobile/src-tauri/migrations/0004_inventory_allocation.sql`, local Rust commands, API issue route, shared API client, inventory UI, manifests and project documentation.
- **Behaviour:** Desktop users can reserve available stock, release an active reservation, and issue all or part of a reservation. On-hand, reserved and available quantities are derived from the movement ledger and active reservations. Issue retries are idempotent.
- **Data/migration impact:** Forward-only SQLite migration adds reservation rows and an index. Existing products, stock movements, settings and records are preserved. PostgreSQL partial issue behaviour now matches the desktop path.
- **Verification:** Frontend `svelte-check` passed with 0 errors and 35 pre-existing deprecation warnings. Desktop and API `cargo check` passed. Full lint/test/package/release verification is pending.
- **Assumptions:** This slice remains bulk-quantity only; serialised units, job-linked reservation screens, multi-location enforcement and connected authentication remain later slices.
- **Rollback:** Use a history-preserving Git revert for the code release; preserve the SQLite file and restore from a verified backup if a migration rollback is required. Do not downgrade the schema destructively.

## 2026-12-31 — v0.10.0 — Purchase goods receipt

- **Scope:** Implement the next purchasing slice: receive all or part of a purchase order into stock.
- **Files:** `apps/api/src/models.rs`, `apps/api/src/routes.rs`, `apps/desktop-mobile/src-tauri/migrations/0003_purchase_receipts.sql`, `apps/desktop-mobile/src-tauri/src/local.rs`, `apps/desktop-mobile/src-tauri/src/lib.rs`, `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, version manifests and documentation.
- **Behaviour:** A user can receive a purchase-order line up to its remaining quantity. The transaction records a receipt stock movement, updates received quantity and changes the order to partially received or received. The UI refreshes the product on-hand quantity.
- **Integrity:** Receipt retries use idempotency keys. Over-receipts, cancelled orders, zero quantities and negative costs are rejected. PostgreSQL uses a transaction and advisory lock per order line; SQLite uses a transaction and the unique movement idempotency key.
- **Data/migration impact:** Adds local SQLite migration `0003_purchase_receipts.sql` for receipt metadata columns. PostgreSQL uses existing stock-ledger columns and requires no new schema migration.
- **Verification:** Rust formatting, workspace Clippy, workspace tests, frontend type-check and production build passed. Live PostgreSQL migration/API tests and installed-app execution remain untested.
- **Rollback:** Use a history-preserving Git revert. Preserve database backups and do not delete stock movements or purchase history; correct mistakes with return/adjustment workflows.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-31 — v0.9.1 — Windows launch window fix

- **Scope:** Remove the visible terminal window that appeared in front of the installed desktop application at launch.
- **Files:** `apps/desktop-mobile/src-tauri/src/main.rs`, version manifests and locks, `CHANGELOG.md`, `docs/DEV_LOG.md`.
- **Behaviour:** The packaged Windows binary now uses the Windows GUI subsystem at its actual binary entry point, so users see only the Real Management window.
- **Root cause:** The subsystem attribute existed on the Tauri library crate but not on the binary crate containing `main`, so the release executable retained console-subsystem behaviour.
- **Data/migration impact:** None. No database or SQLite migration changes.
- **Verification:** Rust formatting, Clippy, tests, frontend type-check/build and Windows MSI/NSIS packaging will be recorded after the release build. Interactive installer launch verification remains pending.
- **Rollback:** Use a history-preserving Git revert. Existing local databases and settings are unaffected.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-31 — v0.9.0 — Purchasing foundation

- **Scope:** Implement the next planned purchasing vertical slice after the standalone SQLite authority.
- **Files:** `apps/api/migrations/0004_purchasing.sql`, `apps/api/src/models.rs`, `apps/api/src/routes.rs`, `apps/desktop-mobile/src-tauri/migrations/0002_purchasing.sql`, `apps/desktop-mobile/src-tauri/src/local.rs`, `apps/desktop-mobile/src-tauri/src/lib.rs`, `apps/frontend/src/lib/api.ts`, `apps/frontend/src/App.svelte`, version manifests and documentation.
- **Behaviour:** Users can create and list draft purchase orders with a supplier, one catalogue product line, quantity, unit cost, currency and notes. The same purchase-order contract is available through PostgreSQL and standalone SQLite.
- **Business rule:** Creating an order records an ordered commitment only; it does not create physical stock or reservations. Receiving, partial receipt, job/customer allocation and supplier reconciliation remain the next purchasing slices.
- **Data/migration impact:** Adds forward PostgreSQL migration `0004_purchasing.sql` and local SQLite migration `0002_purchasing.sql`. Existing product, party, stock and job records are preserved.
- **Verification:** Rust formatting, workspace Clippy, workspace tests, frontend type-check and production build passed. Live PostgreSQL migration/API tests and installed-app execution remain untested because no PostgreSQL service or interactive installer smoke test was available.
- **Rollback:** Use a history-preserving Git revert. Preserve database backups; do not drop purchase-order tables in production. Roll forward with corrective migrations.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-29 — v0.8.1 — Standalone save payload fix

- **Scope:** Correct the installed app’s product save failure reported during standalone testing.
- **Files:** `apps/frontend/src/lib/api.ts`, frontend/Tauri version manifests, `CHANGELOG.md`, `docs/DEV_LOG.md` and generated lockfiles.
- **Behaviour:** Numeric selling prices and repair estimates are converted to decimal strings for the Rust SQLite commands. Tauri command failures now surface their backend message.
- **Root cause:** The frontend sent JSON numbers while the local Rust command input intentionally used string fields for fixed-point SQLite storage; deserialisation failed before the insert.
- **Data/migration impact:** No schema migration. Existing local SQLite records are preserved.
- **Verification:** Record final check and installer results below after release publication.
- **Rollback:** Use a history-preserving Git revert. Existing local databases remain compatible.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-28 — v0.8.0 — Standalone SQLite authority and business identity

- **Scope:** Make the Windows installer usable without a separately managed PostgreSQL/API service before adding more business features.
- **Files:** `apps/desktop-mobile/src-tauri/migrations/0001_local_authority.sql`, `apps/desktop-mobile/src-tauri/src/local.rs`, `apps/desktop-mobile/src-tauri/src/lib.rs`, shared frontend API/UI/CSS, package manifests and locks, README, architecture/data/user documentation, `CHANGELOG.md`.
- **Behaviour:** The installed application creates and migrates a SQLite database in the app-local-data directory. Products, parties, stock receipts, repair assets/jobs, job status history and business settings persist through Rust/Tauri commands. Receipt retries are idempotent and quantities remain fixed-point decimal text.
- **Business identity:** Settings now provides the initial local business identity and default tax configuration. It is intentionally local-only until connected-operation synchronisation is designed.
- **Data/migration impact:** Adds the embedded SQLite migration and creates `real-management.sqlite` on first launch. It does not modify PostgreSQL or import browser fallback records.
- **Verification:** Record exact Rust, frontend and Tauri build results below after the release build. Android and installed-app execution remain untested unless explicitly run.
- **Rollback:** Use a history-preserving Git revert for code. Preserve or back up the app-local SQLite file before uninstalling a test installation; do not delete production data.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

## 2026-12-28 — v0.7.0 — Windows installable application shell

- **Scope:** Package the shared frontend as a Tauri 2 Windows application so the current workflows can be tested outside a browser tab.
- **Files:** `apps/desktop-mobile/`, `Cargo.toml`, version manifests, `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- **Behaviour:** The app builds MSI and NSIS installers using the shared Vite frontend and includes generated application icons. The API remains a separately managed Rust/PostgreSQL service.
- **Data/migration impact:** None. The installer uses the existing browser-local fallback; no database is bundled or changed.
- **Verification:** Local Tauri build produced both Windows installers successfully. API-backed workflows, installer execution smoke test and Android build remain untested here.
- **Assumptions:** SQLite local authority is required before the installer can provide a fully standalone offline workflow.
- **Rollback:** Use a history-preserving Git revert; uninstall the test package through Windows Apps if required. No data rollback is required.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** To be filled after commit, tag, GitHub Release and Pages deployment verification.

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

## Installable application preparation — v0.6.0 follow-up

- **Scope:** Add the Tauri 2 installable shell before expanding business functionality further.
- **Files:** `apps/desktop-mobile/`, `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`.
- **Behaviour:** Windows MSI/NSIS packaging commands are configured around the shared frontend. The shell preserves the local browser fallback and does not claim to bundle PostgreSQL or the API.
- **Verification:** Tauri source configuration added; local installer build remains pending until the Tauri CLI and Windows WebView2/C++ prerequisites are installed and available.
- **Assumption:** The next required infrastructure slice is SQLite local authority so installed desktop testing does not depend on a separate PostgreSQL service.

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

