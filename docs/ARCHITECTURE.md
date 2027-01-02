# Architecture

## Phase 1 decisions

Real Management uses a shared web UI and a Rust domain/backend rather than separate business implementations per platform.

| Boundary | Responsibility | Phase 1 status |
| --- | --- | --- |
| `crates/domain` | Platform-neutral types and business policies | Created |
| `apps/frontend` | Responsive TypeScript/Svelte/Vite UI, usable in browser and Tauri | Shell created |
| `apps/api` | Versioned Axum/Tokio JSON API and PostgreSQL migrations | Product/party persistence slice |
| `crates/persistence` | SQLx adapters for PostgreSQL authority and SQLite local mode | Tauri local adapter added; shared crate planned |
| `crates/sync` | Outbox, cursors, acknowledgements and conflict workflows | Planned |
| `apps/desktop-mobile` | Tauri 2 Windows/Android wrapper and platform adapters | Desktop shell added; platform builds pending |

The authoritative online store will be PostgreSQL. Native local-only mode will use SQLite, while browser caches will use IndexedDB. Clients will never receive database credentials. Online writes will be validated and authorised server-side.

## Persistence slice (v0.5.0)

The API exposes `/health`, `/api/v1/products`, `/api/v1/products/{id}`, `/api/v1/products/{id}/suppliers`, `/api/v1/parties` and `/api/v1/parties/{id}`. Product and party updates increment a record version; archive operations preserve rows rather than deleting linked history. Money is represented by PostgreSQL `NUMERIC` and `rust_decimal` in Rust. The local development API is intentionally unauthenticated and must not be exposed publicly until identity, roles and HTTPS are added.

The v0.4.0 release established catalogue and contacts; v0.5.0 adds the first inventory ledger. Sections 4.3–4.7 remain staged work: later slices will add repair assets/jobs, purchase receipts, invoice/tax/payment transactions, attachments/barcodes and sync conflict handling.

## Inventory ledger slice

Migration `0002_inventory_ledger.sql` adds immutable stock movement rows and active/released/fulfilled reservations. Receipts add positive quantities; issues add negative quantities; available stock is calculated as movement total minus active reservations. Reservation and issue operations take a PostgreSQL advisory transaction lock per product, reject insufficient availability and use idempotency keys for retried receipts/issues. This slice supports bulk quantities only; serialised units, locations beyond a recorded label and stocktake workflows follow in later inventory work.

The standalone SQLite authority now mirrors this allocation lifecycle in forward migration `0004_inventory_allocation.sql`. Reservation and issue commands execute in SQLite transactions, calculate availability from movement and active-reservation rows, support partial fulfilment, and reject duplicate issue idempotency keys. The desktop UI is the primary acceptance path for this slice; the shared API methods remain available for the future connected deployment.

The inventory history slice adds read-only `GET /api/v1/products/{id}/stock/movements` and the matching local command. Inventory displays the existing immutable movements newest-first, including signed quantity, location, source reference and UTC timestamp. It does not permit direct ledger editing; stocktake, adjustments, serial units and enforced multi-location rules remain later slices.

The desktop update checker is deliberately outside the business authority. It reads the public GitHub Releases API over HTTPS, compares the release tag to the packaged frontend version, and presents an explicit release/installer link. It prefers the MSI asset because it supports an in-place Windows update and falls back to NSIS only when necessary. It never modifies the SQLite database or installs software; a future signed Tauri updater can replace this presentation-only adapter after signing, endpoint and rollback policy are established.

Internal refurbishment is a separate business-owned workflow. `refurbishment_jobs` links a catalogue product to repair work and uses `REF-######` numbers and statuses through ready-for-sale/completed. It does not use `repair_assets`, which remain customer-owned equipment, and therefore does not create or alter customer ownership records. Product photos and the business logo are currently validated data URLs in the standalone SQLite authority, with equivalent PostgreSQL metadata tables ready for migration to protected object storage in connected deployments.

## Repair jobs slice

Migration `0003_repair_jobs.sql` adds customer-owned repair assets, unique sequential job numbers, job details and append-only status history. An asset requires a manufacturer serial, custom identifier or explicit `N/A`; it never creates a stock movement. Job status changes are recorded with timestamps and the workflow statuses from the requirements. Parts, labour, approvals and invoices remain separate linked slices.

## Purchasing foundation slice (v0.9.0)

Migrations `0004_purchasing.sql` and local `0002_purchasing.sql` add purchase orders and order lines. An order references a supplier and receives a separate `PO-######` human-readable number. Lines retain catalogue product, quantity, unit cost, tax rate and received quantity as fixed-point values. Creating an order records an ordered commitment only; it does not create physical stock or reservations. Goods receipt, partial fulfilment and job/customer allocation remain the next purchasing slices.

Goods receipt now accepts an order line and quantity, checks the remaining ordered quantity, records a receipt movement with location/cost/source reference and advances the line and order status in one transaction. Repeated requests with the same idempotency key return the existing order without duplicating stock. Job/customer allocation and returns remain later purchasing slices.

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

`apps/desktop-mobile` is the Tauri 2 shell for the shared frontend and produces Windows MSI and NSIS targets. It is deliberately separate from the API process. The installed application creates `real-management.sqlite` in the Tauri application-data directory, copies an existing legacy database forward once when needed, applies embedded forward migrations on startup and exposes local Rust commands for catalogue, contacts, stock receipts, repair intake/status history, business settings and draft purchase orders. PostgreSQL remains the connected authority for online deployments; the local database is not silently merged with it.

The local authority uses UUID record identifiers, UTC timestamps, version fields, archive timestamps and SQLite foreign keys. Stock quantities are stored as decimal text and receipt writes use unique idempotency keys. Business identity is a singleton settings record so the installer can be configured before additional business features are added.

