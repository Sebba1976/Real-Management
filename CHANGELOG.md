# Changelog

## [0.18.0] - 2027-01-02

### Responsive inventory and MSI updates

- Removed the inventory table's horizontal overflow at supported desktop widths by hiding secondary columns responsively and compacting row actions.
- Added a dedicated Edit button and grouped the remaining inventory actions in an accessible dropdown.
- Switched the Windows release target to MSI only so updates use Windows Installer in-place upgrades instead of the NSIS uninstall-choice flow.
- No database migration; existing records and workspace data are preserved.
- Verification: frontend, Rust and Windows MSI packaging checks follow for this feature release.

## [0.17.0] - 2027-01-02

### Product photo gallery

- Support up to six JPEG, PNG or WebP photos per product.
- Show saved and newly selected product photos in a gallery in the product editor.
- Enforce the six-photo limit in both SQLite standalone mode and the PostgreSQL API.
- No database migration; existing product photos remain unchanged.
- Verification: frontend, Rust and Windows packaging checks follow for this feature release.

## [0.16.2] - 2027-01-02

### Desktop IPC argument audit

- Rebuilt the desktop bundle with the product-photo `productId` fix included.
- Corrected reservation release to use the Tauri `reservationId` argument.
- No database migration; existing products, photos and workspace data are preserved.
- Verification: frontend, Rust and Windows packaging checks follow for this patch release.

## [0.16.1] - 2027-01-02

### Product photo IPC fix

- Fixed the standalone Tauri product-photo commands to receive the required camelCase `productId` argument.
- Existing API-mode paths remain unchanged.
- Verification: frontend, Rust and Windows packaging checks follow for this patch release.

## [0.16.0] - 2027-01-02

### Safe Windows updates and workspace preservation

- Changed the update checker to prefer the MSI in-place installer rather than selecting the NSIS EXE by asset order.
- Moved the standalone SQLite workspace to the Tauri application-data directory, outside the installed program's local cache.
- Added a one-time, non-destructive copy of an existing legacy workspace into the new stable location, including SQLite sidecars when present.
- Clarified update and backup guidance in the in-app and written help.
- Verification: frontend, Rust and desktop packaging checks follow for this release.

## [0.15.0] - 2027-01-02

### Inventory movement history

- Added a per-product stock history drill-down showing the immutable movement ledger, quantity, location, source and timestamp.
- Added equivalent SQLite and PostgreSQL API read endpoints.
- Kept the slice read-only and migration-free; existing stock records and reservations are preserved.
- Verification: frontend check/build and Rust format, Clippy and tests passed. Windows packaging and release publication follow.

## [0.14.0] - 2027-01-02

### Help, release actions and What's new

- Added a compact What's new? button and in-app release summary.
- Added an offline-capable Help and task guide under Settings covering current workflows.
- Repaired Windows release and installer actions in the desktop shell using the Tauri opener plugin, with a browser fallback.
- Added an explicit Install update action that opens the official Windows installer; installation remains user-controlled.
- Removed version-specific feature wording from the footer and general page copy.
- Verification: frontend check/build, Rust checks and Windows MSI/NSIS packaging are required for this release.

## [0.13.0] - 2027-01-02

### Refurbishment jobs and business media

- Added internal refurbishment job cards linked directly to purchased catalogue products.
- Added separate refurbishment statuses and job numbers (`REF-######`) without reusing customer repair assets.
- Added product photos with JPEG, PNG and WebP validation, primary-photo metadata and publication approval boundary.
- Added configurable company logo storage and display in the desktop workspace.
- Added forward SQLite and PostgreSQL migrations `0005_refurbishment_media.sql`.

## [0.12.0] - 2027-01-02

### Desktop update checker

- Added Settings → Software updates to query the repository's latest public GitHub Release.
- Added semantic-version comparison and Windows installer/release links when an update is available.
- Kept installation user-controlled; the app does not silently download, replace or execute an installer.
- Verification: frontend type-check passed with 0 errors; production build and full release checks follow.

## [0.11.0] - 2027-01-01

### Desktop inventory allocation

- Added standalone SQLite stock reservations with active, released and fulfilled states.
- Added desktop Reserve, Release and Issue actions with derived on-hand, reserved and available quantities.
- Added idempotent issue movements and partial reservation fulfilment on both local SQLite and PostgreSQL API paths.
- Added forward migration `0004_inventory_allocation.sql`; existing stock and catalogue records are preserved.
- Verification: Rust checks and frontend type-check passed; existing Svelte deprecation warnings remain. Windows installer packaging and release publication follow after the full check suite.

## [0.10.0] - 2026-12-31

### Added

- Added goods receipt for purchase-order lines in PostgreSQL and standalone SQLite.
- Added partial receipt validation, remaining-quantity checks, automatic order status transitions and idempotent receipt retries.
- Added stock movement source, location and unit-cost recording for local receipts.
- Added Receive action to the Purchases workflow; successful receipts update product on-hand quantity.

### Scope and verification

- Receiving creates physical stock; purchase-order creation alone still does not.
- Rust checks/tests, frontend checks/build and Tauri packaging are rerun for this release.
- Live PostgreSQL and interactive installer tests remain untested in this environment.

## [0.9.1] - 2026-12-31

### Fixed

- Fixed the Windows release executable subsystem so the installed Tauri application launches without a visible terminal window.
- Applied the Windows subsystem attribute to the binary entry point, not only the shared library entry point.

### Verification

- Rust checks, frontend checks/build and Windows MSI/NSIS packaging are rerun for this patch release.
- Debug builds may still show a console during developer runs; the packaged release executable is configured as a Windows GUI application.

## [0.9.0] - 2026-12-31

### Added

- Added the first purchasing vertical slice with purchase orders, supplier selection, catalogue product lines, quantities, unit costs, currency, notes and draft status.
- Added PostgreSQL migration `0004_purchasing.sql` and matching SQLite migration `0002_purchasing.sql`.
- Added the Purchases workflow to the shared frontend and wired it to both the Tauri local authority and PostgreSQL API.

### Scope and verification

- Purchase orders record commitments only; they do not add stock until the goods-receipt slice is implemented.
- Rust formatting, Clippy, workspace tests, frontend type-check and frontend build passed.
- Windows installer packaging is rebuilt for this release. Live PostgreSQL migration/API testing and installed-app execution remain untested in this environment.

## [0.8.1] - 2026-12-29

### Fixed

- Fixed standalone product create and update commands by converting frontend numeric selling prices to the Rust SQLite decimal-string contract before invoking Tauri.
- Normalised Tauri command failures into visible error messages instead of the generic save failure text.
- Applied the same decimal conversion to repair-job estimates to prevent the equivalent standalone deserialisation failure.

### Verification and release

- Frontend type-check/build and Rust checks are required for this patch release.
- Windows MSI and NSIS bundles are rebuilt from the verified release commit.

## [0.8.0] - 2026-12-28

### Added

- Added an embedded SQLite local authority to the Tauri installer with automatic first-run migrations.
- Added standalone Rust commands for products, contacts, stock receipts with decimal quantities and idempotency, repair assets/jobs/status history and business identity settings.
- Added the Settings workflow for business name, legal/trading name, ABN, contact details, currency, timezone and default GST settings.
- Added the shared frontend Tauri API dependency so the same build can run in browser or as an installed desktop application.

### Verification and release

- Rust workspace checks, Tauri checks, frontend type-check and production build are required for this release; existing Svelte deprecation warnings remain non-fatal.
- Windows MSI and NSIS installers are built from the same release commit. Installer execution and Android hardware builds remain untested here.
- The local SQLite database is separate from PostgreSQL and is not synchronised or silently merged.

## [0.7.0] - 2026-12-28

### Added

- Added a Tauri 2 installable desktop shell for the shared frontend.
- Added Windows MSI and NSIS bundle targets, application icon assets and desktop build scripts.
- Added packaging prerequisites and clear separation between the installed frontend shell and the PostgreSQL API service.

### Verification and release

- Built `Real Management_0.7.0_x64_en-US.msi` and `Real Management_0.7.0_x64-setup.exe` locally.
- Rust workspace checks and frontend checks/build remain passing; Svelte reports existing deprecation warnings only.
- The installer does not bundle PostgreSQL or the API; full API-backed testing still requires the documented service setup.

## [0.6.0] - 2026-12-28

### Added

- Added customer-owned repair assets with manufacturer serial, custom identifier or explicit N/A validation.
- Added sequential job numbers, repair job cards, priority, intake/promised dates and estimate fields.
- Added job status transitions and append-only status history through the API and Repair Jobs frontend workflow.

### Verification and release

- Rust formatting, clippy, tests, frontend type-check and production build passed.
- Live PostgreSQL migration/API smoke testing remains untested because Docker and `psql` are unavailable in this environment.
- Parts, labour, approvals, purchasing and invoicing remain later linked slices.

### Installable application preparation

- Added a Tauri 2 Windows/Android application shell under `apps/desktop-mobile` with MSI and NSIS bundle targets.
- Added desktop setup/build configuration; the full API-backed workflow remains dependent on PostgreSQL until SQLite local authority is implemented.

## [0.5.0] - 2026-12-28

### Added

- Added the PostgreSQL stock movement ledger and reservation tables.
- Added receipt, reservation, release, issue and stock-summary API operations with fixed-point quantities, availability checks, advisory-lock concurrency control and idempotent receipt/issue retries.
- Added a frontend Receive action and API-backed on-hand quantity loading.

### Verification and release

- Rust formatting, clippy, tests, frontend type-check and production build passed.
- Live PostgreSQL migration/API smoke testing remains untested because Docker and `psql` are unavailable in this environment.
- Serialised units, stocktakes, jobs, purchasing, invoicing, authentication and deployment of the API remain later slices.

## [0.4.0] - 2026-12-28

### Added

- Added the first Rust/Axum PostgreSQL API and explicit foundation migration for products, shared parties/roles and supplier-specific product data.
- Added UUID identifiers, archive-safe records, optimistic versions, UTC timestamps, fixed-point money fields, foreign keys, uniqueness checks and indexes.
- Added API-backed product/contact loading, create, edit and archive actions to the frontend, while retaining local browser fallback when no API URL is configured.
- Added Docker Compose PostgreSQL development service and `.env.example` configuration template.

### Verification and release

- `cargo check --workspace` and frontend `npm run check` passed; Svelte reported legacy-syntax deprecation warnings only.
- Live PostgreSQL integration, authentication, stock/job/purchase/invoice transactions, Tauri, Windows and Android remain untested or out of scope for this slice.
- This release is an implementation milestone, not a production deployment.

## [0.3.1] - 2026-12-22

### Added

- Added a GitHub Actions Pages deployment for the shared frontend.
- The `phase1-foundation` branch now builds and publishes `apps/frontend/dist` to the repository Pages site.

### Verification and release

- Local Rust and frontend checks/build passed before publication.
- GitHub Actions and live Pages URL require remote verification after the workflow runs.

## [0.3.0] - 2026-12-22

### Added

- Added the first usable local workflow: dashboard, product catalogue, customer/supplier contacts, search, validation and browser persistence.
- Added responsive navigation and summary cards for catalogue quantity, contacts and catalogue value.

### Verification and release

- Frontend type-check/build and Rust checks passed; browser-control smoke testing was unavailable after the dev server started.
- API, PostgreSQL, SQLite sync, Tauri, Windows and Android workflows are not part of this slice.

## [0.2.1] - 2026-12-22

### Fixed

- Configured relative Vite asset paths so the packaged `dist/index.html` works when opened directly from a local file URL.

### Verification and release

- Rust checks and frontend type-check/build passed.
- Local browser smoke test passed from `file:///.../apps/frontend/dist/index.html`.
- Native Windows and Android builds remain untested.

## [0.2.0] - 2026-12-22

### Added

- Established the Rust workspace and platform-neutral domain crate.
- Added the shared Svelte/Vite frontend shell with accessible foundation status content.
- Added architecture, data-model, user-guide and development-log documentation for Phase 1.

### Verification and release

- Rust and frontend checks passed; see [`docs/DEV_LOG.md`](docs/DEV_LOG.md).
- Native Windows and Android builds are not yet implemented or verified.
- Release URL and commit will be recorded after publication.

