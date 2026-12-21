# Real Management — project engineering instructions

## 1. Project purpose

- Application name: **Real Management**.
- Repository: https://github.com/Sebba1976/Real-Management
- Build an integrated inventory, customer/supplier, repair job, purchasing, sales and invoicing management application. Windows desktop, Android and online browser versions must interoperate with the same records and business rules.
- Initially support one business, multiple users, devices and stock locations. Keep the data model extensible to multiple businesses without prematurely implementing multi-tenancy.
- Default to Australian English, AUD, configurable Australian GST, and local date/time display. Keep currency, tax, business identity and jurisdiction configurable. Do not hard-code them into business logic.

## 2. Operating model and integrity

The user describes changes in natural language. Work directly in the currently opened repository and preserve functioning code. Never regenerate the application from scratch unless explicitly requested. Respond concisely and only suggest unrelated features when asked or needed for correct operation. Include plain-language comments for significant functions, behaviour, settings and UI styling controls; avoid comments that merely repeat obvious syntax.

1. Inspect this file, nested AGENTS.md instructions, relevant code, documentation, repository status, remote and current version before editing.
2. Identify the smallest necessary set of files/functions. Make targeted changes, preserving unrelated behaviour, branding, settings, stored data and functionality.
3. Avoid unnecessary refactors, renames, dependencies and formatting-only edits. Do not replace whole files where a targeted modification is sufficient. Explain unavoidable whole-file changes.
4. Do not silently change user-visible behaviour. Maintain backward compatibility, provide safe migrations, and protect previous records and settings.
5. Never overwrite or delete production databases, credentials, backups or user files. Never force-push, rewrite shared history or bypass required checks.
6. Preserve unrelated uncommitted user changes; never stage or revert them. Flag conflicts. Ask only when genuinely blocked or a consequential/destructive decision requires approval; otherwise make explicit safe assumptions.
7. For nontrivial changes use a feature branch or safe checkpoint. Follow the repository's branch protection and existing conventions.
8. Keep business logic modular, documented and testable. Validate authorisation and business rules server-side, not only in the UI.

## 3. Architecture and platform strategy

Use Rust as the primary language for the domain and backend, with a shared web-based UI, rather than three independent applications.

- **Native applications:** Tauri 2 for Windows and Android. Reuse the shared frontend and Rust core. Verify mobile plugin and printer/camera capabilities early. Provide fallbacks where a platform feature is unavailable.
- **Shared frontend:** TypeScript, Svelte, Vite, accessible HTML/CSS and responsive SPA navigation. Package the UI within Tauri and separately host the same frontend for browser access. The browser app does not require Tauri.
- **Rust core:** reusable domain/application crates for inventory, contacts, jobs, purchasing, invoicing, taxes, validation and synchronisation.
- **API:** Rust, Axum, Tokio, Serde, SQLx and a versioned HTTPS JSON API. Maintain a documented API contract (prefer OpenAPI). Use adapters for external services.
- **Authoritative online database:** PostgreSQL with transactions, foreign keys, unique constraints, indexes and explicit schema migrations. Never expose direct database credentials to clients.
- **Local storage:** SQLite for native standalone mode and offline caches; IndexedDB for browser caches. Connected deployments use the server as the authority. Offline validation in native apps may use the Rust core; the server revalidates changes on sync.
- **Attachments:** protected object storage for online mode, controlled local files/cache for offline mode, with database metadata and thumbnails.
- **Platform integrations:** portable PDF documents and labels; platform-specific adapters for printing, barcode scanning, file access and secure credentials.
- **Toolchain:** use stable supported dependencies, commit Cargo.lock and the frontend lockfile, and pin CI tooling. Do not change frameworks without approval. A fully Rust/WASM UI is an optional alternative, not a requirement.
- Official Tauri documentation: https://v2.tauri.app/ and https://v2.tauri.app/start/frontend/.

Suggested repository structure (adapt to existing code; do not reorganise working files just to match this):

```text
AGENTS.md
Cargo.toml
Cargo.lock
crates/domain/
crates/application/
crates/persistence/
crates/sync/
apps/api/
apps/frontend/
apps/desktop-mobile/   # Tauri native wrapper
migrations/
tests/
docs/ARCHITECTURE.md
docs/DATA_MODEL.md
docs/USER_GUIDE.md
docs/DEV_LOG.md
docs/DEV_LOG.docx
.github/workflows/
CHANGELOG.md
README.md
.env.example
```

## 4. Data integrity and business requirements

Use UUIDs for stable internal IDs, including offline records. Separate human-readable SKUs, job numbers, purchase-order numbers and invoice numbers. Store created/updated timestamps, responsible user, record versions and archive status. Store UTC timestamps and present in the business timezone. Use fixed-point/decimal arithmetic for quantities, money and taxes, never binary floating-point; store currency explicitly. Enforce database relationships and uniqueness. Historical transactions must retain their original values when catalogue prices or contact details change.

### 4.1 Inventory catalogue and product items

Each product must support:

- Product name, brand/manufacturer, model/part number, category/subcategory, internal SKU, description, unit of measure, condition (new, refurbished, used, NOS), selling price, currency, applicable tax setting and optional tax override.
- Multiple suppliers, each with supplier-specific item number, cost, currency, preferred status, pack size, minimum order quantity, lead time and cost update timestamp; do not overwrite one supplier's information with another's.
- Multiple photographs, primary photo, captions and explicit internal/publication permissions; manufacturer barcode, internal barcode/QR code, alternate part numbers and searchable custom identifiers.
- Reorder threshold, target stock, warranty information, location/bin and active/archive status.

Separate a catalogue product from its physical stock units and movement history. Allow bulk quantity entry for interchangeable products and individual tracking for serialised products. A tracked unit has an internal ID, product, acquisition/receipt reference, actual acquisition cost, identifier, condition, location and status.

When linking a specific unit to a customer or job, require a manufacturer serial number, explicit **N/A** selection, or custom identifier. Store the identifier type separately; multiple N/A units must remain distinctly identifiable. Detect inappropriate duplicate serials/custom IDs. Allow creation of individual units from existing bulk stock without double-counting.

Customer-owned equipment brought in for repair is a separate asset, not business-owned sale stock. It may reference a product catalogue entry but must not affect sale stock availability.

### 4.2 Stock ledger and availability

- Use an auditable stock movement ledger rather than independently editable totals. Track receipts, reservations, releases, issues/consumption, sales, returns, transfers, stocktakes, adjustments, quarantine, damage and write-offs.
- Display on-hand, reserved, available, on-order and unavailable quantities distinctly. Available = serviceable on-hand minus active reservations.
- Linking business-owned stock to a customer or job immediately reserves the item and decreases available quantity. Issuing/installing/selling it decreases on-hand and clears the associated reservation; never deduct twice. Cancelling an unused reservation restores availability. Installed parts require an explicit recorded reversal/return if removed.
- Merely linking an ownership record or customer-owned repair asset does not adjust inventory.
- Purchase orders increase on-order only. Receiving creates physical inventory. A receipt earmarked for a job/customer creates its reservation in the same transaction.
- Support partial quantities, partial fulfilment, multiple locations, stock transfers and stocktaking. Require reason and user for stock adjustments.
- Prevent negative available stock and double allocation by default. Use transactions, database constraints, concurrency checks and idempotent requests.
- Preserve actual historical acquisition cost independently of a supplier's current price. Initially use specific identification for tracked units and weighted-average cost for interchangeable items, unless a different valuation policy is agreed. Document the chosen method.
- Provide a drill-down view of movements, allocation history, source documents and stock availability for each product.

### 4.3 Customers and suppliers

Use a common contact/party model allowing customer, supplier or both roles. Support personal/organisation name, trading/legal name, contact persons, phone, email, billing/shipping addresses, relevant tax/business ID (e.g. ABN), payment terms, default tax setting, currency, notes, communication preferences and active status.

- Customer profile: purchased/supplied items, identifiers, repair assets, jobs, quotes, invoices, payments, credits, warranty, ordered/reserved items and communication history.
- Supplier profile: products and supplier-specific item numbers/prices, quotations, purchase orders, receipts, returns and outstanding supply items.
- Provide search, duplicate warnings and controlled merge/archive, preserving historical links. Restrict sensitive records to authorised users.

### 4.4 Repair job cards

- Unique human-readable job number, customer/contact, intake timestamp, promised date, technician, priority and status.
- Equipment: catalogue reference or free-text details, brand/model, serial/N/A/custom ID, condition, accessories supplied, intake photos.
- Client-reported fault, observations, diagnostics, estimate, quote, customer approval, work performed, labour/time entries, used parts and consumables, external services, tests, warranty and notes. Separate internal from customer-visible notes.
- Link stock reservations, supplier orders, purchase lines, part receipts, installed components, quotations and invoices. Show whether a part is ordered, received, reserved, installed or invoiced.
- Typical statuses: Draft, Booked, Received, Diagnosing, Awaiting Approval, Awaiting Parts, Repairing, Testing, Ready for Collection, Completed, Collected, Cancelled. Allow configuration while enforcing valid transitions and maintaining chronological history with actor and timestamps.
- Record real customer approval and agreed estimate, without fabricating signatures or consent. Support printable job card, intake receipt, quotation and repair report. Check unresolved orders, reservations and charges before closure.

### 4.5 Purchasing and goods receipt

- Create purchase orders with unique references, supplier, order dates, shipping, item/supplier code, quantity, unit cost, tax, freight, discounts, currency and status.
- Allocate all or part of a purchase-order line to one or more specific jobs/customers at ordering time. Display earmarked parts in linked customer/job profiles immediately as ordered, not received or available.
- Track ordered, partially received, received, backordered, returned and cancelled quantities.
- When goods arrive, select order lines and received quantities, actual costs, locations and tracking identifiers. Atomically record receipt, add physical stock and reserve designated quantities automatically for linked jobs/customers. Notify responsible users that parts are available.
- Support split/partial shipments, shortages, surplus, unallocated stock and returns. Do not duplicate stock receipts when reconciling supplier bills. Store supplier invoice/reference separately.
- Repeated receiving requests and sync retries must be idempotent; never create duplicate inventory.

### 4.6 Quotations, sales, invoicing and payments

- Create quotations/estimates and invoices from direct sales, quotes or jobs. Support products, labour, services, freight, discounts and custom descriptions. Include customer/billing snapshots, dates, currency, line descriptions, quantities, rates, tax, totals, payment terms and status.
- System-wide, effective-dated configurable tax codes/rates support GST or other taxes; tax-inclusive/exclusive prices, exempt/zero-rated/out-of-scope items and configurable rounding. Default resolution order: transaction-line override, product tax setting, customer/supplier tax default, then system default. Document and display resolved rates; restrict overrides to authorised users and record reasons. Supplier defaults apply to purchases; customer defaults apply to sales.
- Snapshot resolved taxes and monetary totals on issue. Settings changes cannot alter historical issued invoices. Verify local tax invoice wording, identifiers, rounding, reporting and retention requirements against official jurisdiction guidance before production release; do not assume configuration alone ensures compliance.
- Assign final sequential invoice numbers only at invoice issue using an atomic server-side sequence and unique constraint per business/series. Use configurable prefixes/series. Drafts use temporary IDs; connected offline devices cannot assign final invoice numbers. Local-only mode assigns numbers transactionally in its local authoritative database.
- Never reuse final numbers, silently renumber documents or delete issued invoices. Retain audit records of voids/gaps. Correct issued documents via cancellation, credit note or corrective invoice as applicable.
- Issue invoices and relevant stock postings consistently in idempotent transactions. Invoicing repairs must not consume parts already issued/installed a second time.
- Record partial and full payments, dates, methods, bank/reference details, credits, refunds, owing balances and overdue status. Do not store raw payment-card details.
- Create printable/downloadable PDF invoices, quotes and credit notes with configurable business branding, statutory details, payment instructions and email/export. Support configurable document templates without altering historical records.
- Reports: sales, tax collected/paid, purchasing, stock valuation, gross margin, outstanding invoices, payments, reorder lists and job/parts status. Make historical reporting reproducible and identify estimates. Preserve export/integration capability for accounting software; full accounting/payroll is not initial scope.

### 4.7 Photos, barcodes, QR codes and sales integration

- Multiple product and job photos/documents; camera/file upload, thumbnail generation, original preservation, image orientation, type/size validation, and internal versus publication-approved images.
- Print Code 128 and/or QR labels for product SKU and individual stock-unit IDs; retain original manufacturer barcodes. Do not invent retail GTINs. Configurable label size, paper, quantity and readable text. Verify 1:1 print size and provide printable PDF fallback.
- Scan to search, receive and allocate via keyboard-wedge barcode scanner, supported Android camera and manual entry fallback.
- QR codes must not expose private customer information, credentials or internal data. Public codes may link to approved public listings only.
- Design provider-neutral adapters for online product listings, syncing approved pictures, descriptions, prices, availability, external IDs and operation/error status. Start with preview/export; implement a specific marketplace only after its API and mapping are agreed.
- Never publish product images or listings without authorised action. Never expose supplier costs, private job records or customer data. Online orders reserve stock centrally and use idempotent external order references to prevent duplication.

## 5. Offline operation and multi-device synchronisation

- Support explicit local-only and connected modes. Local mode: authoritative SQLite on one device. Connected mode: central PostgreSQL authority plus device caches. Migrate local data to online mode via a controlled import/cutover wizard with backup, validation and conflict report; never silently merge databases.
- Permit offline browsing and draft creation/allowed edits. Offline stock allocations are provisional until confirmed online; show pending versus confirmed. In connected mode, final invoice issuance and globally constrained actions require connectivity.
- Sync using durable outbox/queue, unique operation IDs, record versions, acknowledgements, retries, incremental change cursors and tombstones. Revalidate all operations server-side.
- Detect conflicts explicitly. Never use last-write-wins for financial documents, ownership, serials or stock quantities. Provide resolution workflows. Protect pending writes across restart.
- Show connectivity, last successful sync time, pending operations and actionable errors. Restrict permission-scoped caches and protect credentials; clear/revoke caches upon sign-out where supported.

## 6. UI and workflow

- Navigation: Dashboard, Inventory, Customers, Suppliers, Jobs, Purchases, Quotes & Invoices, Reports, Settings.
- A practical restrained business UI: sortable/filterable desktop tables, configurable columns, detail panes, touch-friendly Android screens for intake, scanning, receiving and job updates. Use a single responsive design system, central CSS/theme tokens, sensible spacing, keyboard navigation and accessible labels/contrast; do not rely on colour alone for status.
- Global search by product, brand, model, SKU, barcode, serial/custom ID, customer, supplier, job, PO and invoice number.
- Related record links and drill-down history must reduce duplicate entry. Dashboard lists low stock, jobs awaiting action/parts, outstanding orders/invoices and synchronisation issues.
- Clear loading/empty/error states, actionable validation, unsaved-change protection and confirmations for irreversible operations. Maintain consistent print-specific styling.

## 7. Security, configuration and management

- Business identity/logo, tax, currency, timezone, number series, payment terms, categories, units, locations, printers/labels and document templates are configurable.
- Initial roles: Admin, Sales/Reception, Technician, Read-only. Enforce permissions on the server, not only by hiding UI. Follow least privilege.
- Use established authentication/session/crypto libraries, secure web cookies and native secure token storage, TLS, parameterised queries, rate limiting, safe file handling and server-side validation. Never embed database credentials in clients.
- Never commit secrets, API tokens, keystores, production databases or real customer/business data. Provide .env.example placeholders; use secure environment/secret management.
- Audit important stock, tax, financial, user/permission, job, receiving, export and publication activity.
- Back up both database and attachments; verify restore into a separate test environment. Protect production data and use safe migrations. Never automate destructive migrations.
- Import/export CSV with mapping, preview, validation, duplicates and batch IDs. Restrict sensitive exports, protect against spreadsheet formula injection and maintain archived rather than deleted linked records. Document retention and privacy procedures.

## 8. Phased implementation and acceptance tests

Deliver small working vertical slices; do not build everything in one change. Each completed change follows the release process below.

1. Foundation: inspect existing repository; confirm architecture; toolchains, shared UI, Rust workspace, Tauri/API, migrations, CI, versioning and release workflow. Prove browser/Windows functionality and Android build feasibility early.
2. Catalogue/contacts: products, multiple suppliers, customer/supplier profiles, images and search; local persistence and validation.
3. Inventory: movement ledger, quantity/serial stock, reservations, locations, stocktakes, scanning and labels.
4. Jobs: intake, customer-owned assets, workflow/history, labour, parts, approvals and printed job cards.
5. Purchasing: orders, allocations by job/customer, partial receipts, automatic reservations, returns and reconciliation.
6. Sales: quotes, invoice conversion, tax, sequential issue, PDF, payments, credits, reports.
7. Connected operation: central database, identity, sync and conflict handling. Design these contracts from step 1; validate multi-device transaction integrity before production.
8. Polish: Android hardware tests, marketplace adapters, backup/recovery, accessibility and operational documentation.

Minimum regression scenarios as corresponding features are built:

- One product, two suppliers, distinct costs/item numbers.
- Receive five interchangeable units; reserve one for a job (four available), issue it without double-decrement, release unused reservations correctly.
- Customer-owned repair asset does not change sale stock. Serialized unit cannot be allocated twice; N/A units remain distinct.
- Partial receipt of a customer-linked order creates the appropriate reservation, remainder stays on order; retry does not duplicate stock.
- Job invoice includes installed parts only once. Concurrent invoice issuance produces distinct sequential numbers. No number reuse after credit/void.
- Exact inclusive/exclusive tax, discounts, overrides, zero-rate, rounding and immutable issued invoice totals.
- Offline draft survives restart, conflicting allocations fail visibly, retry does not duplicate movements/documents.
- Verify backup/restore of database and attachments. Test Windows, browser and Android separately; disclose targets not executed or requiring hardware.

## 9. Mandatory Git, versioning and release workflow

**Every completed change, including documentation-only changes, must be committed, pushed and published as a new GitHub Release to https://github.com/Sebba1976/Real-Management.** The user authorises the routine workflow for this repository only. This supersedes any prior instruction to merely suggest a commit.

1. Inspect status, remote, branch, recent commits and tags. Verify intended repository and upstream. Fetch as needed; preserve unrelated changes and avoid overwriting remote history. Explain the intended change briefly.
2. Implement the smallest scoped patch and safe migration if required. Run relevant tests: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, frontend lint/type-check/test/build, API/database integration and platform builds/smoke tests as applicable. Use existing documented tooling where different. Record failures and untested targets.
3. Update CHANGELOG.md and the development documentation. Increment a unique Semantic Version: MAJOR incompatible, MINOR backwards-compatible features, PATCH fixes/documentation. Keep applicable manifests, app/package versions aligned; Android version codes must increase. Never reuse tags.
4. Review diff and staged files. Stage only this request's changed files and related documentation/version updates, not unrelated edits, secrets, private data or build junk. Commit with a meaningful message and push the intended branch. Respect PR/merge and branch protection; release only the approved release commit after checks. No force-pushes or bypassing protections.
5. Create and push a unique annotated tag `vMAJOR.MINOR.PATCH` on the verified release commit. Publish an actual GitHub Release for that tag (a tag alone is not a Release), with release notes and correct commit. Prefer authenticated GitHub CLI or a single existing GitHub Actions release workflow; do not create duplicate releases/tags.
6. Attach appropriate successfully built Windows packages/installers, Android APK or configured distributable, browser build/deployment packages and checksums as applicable. Clearly mark unsigned/untested targets. Documentation-only releases may contain source/documentation only. Do not publish an installer known to be broken as stable.
7. Verify remote commit, tag, Release URL, CI and artifact results. If authentication, signing, permission or required checks fail, preserve work, report exact blockers and safe remaining commands. Do not claim success unless verified. GitHub Release publication is not live online deployment; report deployment separately and use the approved host workflow.

Typical commands (substitute actual files, branch and unused release version; follow configured automation rather than duplicating it):

```sh
git status --short --branch
git remote -v
git diff
git add -- <specific-changed-files>
git diff --cached
git commit -m "<meaningful change>"
git push origin <intended-branch>
git tag -a vX.Y.Z -m "Real Management vX.Y.Z"
git push origin vX.Y.Z
gh release create vX.Y.Z --verify-tag --title "Real Management vX.Y.Z" --notes-file <reviewed-release-notes>
gh release view vX.Y.Z --repo Sebba1976/Real-Management
```

## 10. Documentation

- README.md: setup, toolchain, development, testing, build and deployment.
- docs/ARCHITECTURE.md: decisions, boundaries, API, sync, stock, invoicing and tax rules. docs/DATA_MODEL.md: entities, relationships, invariants and migrations. docs/USER_GUIDE.md: operational workflows, imports/exports and backup/restore.
- CHANGELOG.md: chronological date, version, request, changes, files, rationale, verification, migration and rollback guidance.
- Maintain docs/DEV_LOG.md as the authoritative development record, and regenerate docs/DEV_LOG.docx for every change when document generation is available. Use reproducible export when possible. Include scope, date/version, files changed, rationale, behaviour, migrations, verification/untested targets, assumptions, rollback and release references. Do not claim DOCX generation when unavailable; update Markdown and record DOCX export as pending. Use predictable release URLs and post-release confirmation to avoid endless bookkeeping-only commits.
- Provide safe rollback instructions; use history-preserving git reverts and forward migrations or verified backups where applicable rather than destructive resets or schema downgrades.

## 11. Response format for every change

- Goal and scope.
- Files changed and why.
- Verification results, failed or untested items.
- Data/migration implications, assumptions, backup or rollback requirements.
- Version, commit hash, remote branch, tag and verified GitHub Release URL; separately state web deployment status.
- Relevant exact git add, commit, push and release commands used (or remaining commands and blockers).
- DOCX development log status/location.

Never describe a change as fully complete when a required check, push or release failed. Distinguish implementation, verification and actual publication.
