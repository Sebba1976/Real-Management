# Architecture

## Phase 1 decisions

Real Management uses a shared web UI and a Rust domain/backend rather than separate business implementations per platform.

| Boundary | Responsibility | Phase 1 status |
| --- | --- | --- |
| `crates/domain` | Platform-neutral types and business policies | Created |
| `apps/frontend` | Responsive TypeScript/Svelte/Vite UI, usable in browser and Tauri | Shell created |
| `apps/api` | Versioned Axum/Tokio JSON API and PostgreSQL migrations | Product/party persistence slice |
| `crates/persistence` | SQLx adapters for PostgreSQL authority and SQLite local mode | Planned |
| `crates/sync` | Outbox, cursors, acknowledgements and conflict workflows | Planned |
| `apps/desktop-mobile` | Tauri 2 Windows/Android wrapper and platform adapters | Desktop shell added; platform builds pending |

The authoritative online store will be PostgreSQL. Native local-only mode will use SQLite, while browser caches will use IndexedDB. Clients will never receive database credentials. Online writes will be validated and authorised server-side.

## Persistence slice (v0.5.0)

The API exposes `/health`, `/api/v1/products`, `/api/v1/products/{id}`, `/api/v1/products/{id}/suppliers`, `/api/v1/parties` and `/api/v1/parties/{id}`. Product and party updates increment a record version; archive operations preserve rows rather than deleting linked history. Money is represented by PostgreSQL `NUMERIC` and `rust_decimal` in Rust. The local development API is intentionally unauthenticated and must not be exposed publicly until identity, roles and HTTPS are added.

The v0.4.0 release established catalogue and contacts; v0.5.0 adds the first inventory ledger. Sections 4.3–4.7 remain staged work: later slices will add repair assets/jobs, purchase receipts, invoice/tax/payment transactions, attachments/barcodes and sync conflict handling.

## Inventory ledger slice

Migration `0002_inventory_ledger.sql` adds immutable stock movement rows and active/released/fulfilled reservations. Receipts add positive quantities; issues add negative quantities; available stock is calculated as movement total minus active reservations. Reservation and issue operations take a PostgreSQL advisory transaction lock per product, reject insufficient availability and use idempotency keys for retried receipts/issues. This slice supports bulk quantities only; serialised units, locations beyond a recorded label and stocktake workflows follow in later inventory work.

## Repair jobs slice

Migration `0003_repair_jobs.sql` adds customer-owned repair assets, unique sequential job numbers, job details and append-only status history. An asset requires a manufacturer serial, custom identifier or explicit `N/A`; it never creates a stock movement. Job status changes are recorded with timestamps and the workflow statuses from the requirements. Parts, labour, approvals and invoices remain separate linked slices.

## Cross-cutting rules

- UUIDs identify records; human-readable document numbers are separate values.
- UTC timestamps are stored and business-local time is used for display.
- Money, tax and quantities use fixed-point decimal representations and retain currency.
- Historical documents snapshot customer, address, pricing and resolved tax values.
- Stock is an auditable movement ledger. Available stock is serviceable on-hand less active reservations.
- Offline allocations are provisional until server confirmation; financial and globally constrained actions require connectivity in connected mode.

## Platform proof plan

The frontend shell is designed to render in a browser and is suitable for Tauri packaging. Windows and Android Tauri builds are not claimed as verified in this release because the native wrapper and platform toolchains have not yet been added. Before Phase 1 is closed, add the wrapper, run a Windows smoke build, and document Android SDK/NDK and plugin capability checks for printing, camera and secure storage.

## Installable application boundary

`apps/desktop-mobile` is the Tauri 2 shell for the shared frontend and produces Windows MSI and NSIS targets. It is deliberately separate from the API process. The current installer can test the browser-local catalogue/contact fallback; API-backed inventory and repair jobs still require PostgreSQL and the Rust API. The next infrastructure slice is SQLite local authority so the installer can run the full tested workflow without a separately managed database.

