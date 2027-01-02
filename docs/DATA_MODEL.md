# Data model foundation

Migration `apps/api/migrations/0001_foundation.sql` creates the first production-shaped PostgreSQL boundary. It stores catalogue products, shared parties/roles and supplier-specific commercial data without conflating catalogue records with physical stock or customer-owned assets.

## Local SQLite authority

The installed Tauri application uses the embedded migration at `apps/desktop-mobile/src-tauri/migrations/0001_local_authority.sql`. It creates local `products`, `parties`, `stock_movements`, `repair_assets`, `repair_jobs`, `repair_job_status_history` and singleton `business_settings` tables. UUIDs are used for record IDs, decimal quantities and prices are stored as text, timestamps are UTC ISO-8601 strings, and archive/version fields preserve history. The local schema is a standalone authority for the current offline workflow; it is not automatically imported into PostgreSQL.

`business_settings` is the initial configurable business identity boundary. It stores business/legal/trading names, ABN, contact details, address, currency, timezone and default tax settings. These values are workspace configuration and are not historical invoice snapshots; invoicing will snapshot resolved values when that slice is implemented.

The purchasing foundation adds `purchase_orders` and `purchase_order_lines` in both authorities. Orders reference a supplier party; lines reference catalogue products and store quantity, unit cost, tax rate and received quantity as fixed-point decimals. Order numbers are separate from UUIDs and are never derived from product SKUs. Receipt transactions advance `received_quantity` and create stock movements atomically. The local authority stores receipt location, unit cost and source reference in the forward `0003_purchase_receipts.sql` migration.

The local authority adds `stock_reservations` in `0004_inventory_allocation.sql`, keyed by UUID and linked to products. Active quantities reduce available stock; release restores it without deleting history; issue either fulfils the reservation or reduces it by the issued quantity. Stock issues are negative immutable movements and use an idempotency key to protect retries.

## Initial entity groups

- **Party**: shared customer/supplier identity with role records, contact details, addresses and tax defaults.
- **Product**: catalogue description, SKU, identifiers, tax setting and commercial defaults.
- **ProductSupplier**: supplier-specific item number, cost, currency, pack size, order minimum and lead time.
- **StockUnit**: physical business-owned unit with acquisition cost, identifier type/value, condition, location and status.
- **StockMovement**: immutable receipt, reservation, release, issue, return, transfer or adjustment event with actor, reason and source document.
- **RepairAsset**: customer-owned equipment; it may reference Product but never changes business stock.
- **Job**: repair workflow and history, with separate internal/customer-visible notes and linked reservations.
- **PurchaseOrder / PurchaseLine / Receipt**: ordered, earmarked and received quantities with idempotent receipt operation IDs.
- **Quote / Invoice / Payment**: document snapshots, effective tax resolution and issue-time numbering/audit history.

## Invariants to encode in migrations and application transactions

1. A stock reservation cannot make available quantity negative.
2. Issuing an already reserved item clears that reservation and creates one issue movement; it does not deduct twice.
3. Customer-owned repair assets never create stock movements.
4. Serial and custom identifiers are unique where applicable; `N/A` is an identifier type, not a shared identifier value.
5. Purchase receipts are idempotent and cannot exceed the unreceived line quantity without an explicit surplus path.
6. Issued invoice numbers are allocated atomically per business/series and are never reused.
7. Issued document totals and tax resolutions are immutable; corrections use credit/cancellation workflows.

The migrations include UUID primary keys, archive timestamps, optimistic record versions, UTC timestamps, fixed-point numeric money fields, foreign keys, uniqueness checks and lookup indexes. `0002_inventory_ledger.sql` adds immutable movement entries and reservation rows; available stock is derived rather than independently edited. Stock movements are idempotent for receipt/issue retries and reservation operations are concurrency-checked. Jobs, purchasing receipts and invoices require later forward migrations and transactional regression tests.

The inventory history view reads `stock_movements` without changing the schema. Movement quantities remain signed fixed-point values, and the UI presents the location, source reference and UTC creation timestamp for audit and troubleshooting.

`0003_repair_jobs.sql` adds `repair_assets`, `repair_jobs` and `repair_job_status_history`. Customer-owned assets are linked to a party and may reference a catalogue product, but have no stock-ledger relationship. Job numbers are allocated from a database sequence and status history is retained when the current status changes.

`0005_refurbishment_media.sql` adds `refurbishment_jobs`, linked to business-owned catalogue products, and `product_photos`. Refurbishment jobs have independent `REF-######` numbers and statuses; they are never represented as customer repair assets. Photos retain data, caption, primary-photo and publication-approval fields. `business_settings.logo_data_url` stores the current company logo for the desktop workspace; connected storage should move image bytes to protected object storage before production publication.

