# User guide

The first workflow is available through Dashboard, Inventory, Customers & Suppliers, Repair Jobs and Settings. In the installed Windows application, records are stored in the local SQLite authority. Add products with a unique SKU, opening quantity and AUD selling price; add customer or supplier contacts; use the search fields to filter records; select Edit to update a saved row; use Archive to hide it without deleting the database row.

The Settings page includes an in-app Help and task guide with the current step-by-step workflows. The What's new? button in the lower-right corner summarises the latest release.

In Inventory, select History on a product row to inspect its stock movements. Entries are read-only and show the signed quantity, movement type, location, source and timestamp; use Receive, Reserve, Release or Issue for supported changes.

Use Settings before entering operational data to save the business identity and default tax details for this local workspace. The identity is currently local-only and is not yet synchronised to the PostgreSQL API.

For API mode, start PostgreSQL, set `DATABASE_URL`, run `cargo run -p real-management-api`, then build the frontend with `VITE_API_BASE_URL=http://127.0.0.1:8787`. The frontend will load and save products and parties through the Rust API. Use Receive on an inventory row to create an idempotent stock receipt. Use Reserve to reduce available stock for a job/customer reference, Release to return an unused reservation, and Issue to consume stock; partial issues leave the remaining reservation active. The public GitHub Pages site remains a browser-local demonstration because GitHub Pages cannot host the Rust service or PostgreSQL.

To check for a newer desktop release, open Settings and select Check for updates under Software updates. The app prefers the MSI in-place installer, then falls back to the NSIS EXE only if no MSI is available. Use View release to inspect the official release notes or Download MSI update to download the installer, then close the current app and run it manually. The app does not silently install updates. The workspace is stored outside the installed program and an existing legacy database is migrated forward on first launch; keep a backup before upgrading.

For second-hand stock that needs work before sale, open Repair Jobs → Internal refurbishment. Select the catalogue product, record the repair required, priority, estimate and internal notes, then advance the job through diagnosing, repairing, testing, ready for sale and completed. This job is internal and does not create a customer-owned repair asset. Add up to six JPEG, PNG or WebP photos per item from the product form in Inventory; select Edit on a saved item to view its photos in a gallery. The first photo is used as the catalogue thumbnail. On smaller desktop windows, secondary inventory columns collapse automatically; use Edit for catalogue changes and Actions for stock operations. Add the company logo in Settings → Business identity; it appears in the workspace and is retained for future document templates.

Open Repair Jobs to create a customer-owned intake. Select a customer, describe the equipment, choose manufacturer serial, custom ID or explicit N/A, record the reported fault and create the job card. The Advance action records the next workflow status in the local SQLite or API history. Customer-owned assets do not alter sale stock.

Open Purchases to create a draft purchase order. Select a supplier and catalogue product, enter the quantity and unit cost, and optionally add notes. The order records a supplier commitment and receives a unique `PO-######` reference. It does not increase stock until goods receipt is implemented; do not treat a draft order as available inventory.

Select Receive on an order to record all or part of the remaining quantity. The receipt creates physical stock in the selected product ledger, records the order as partially received or received, and rejects quantities above the outstanding balance. Retrying the same receipt is safe because the backend uses an idempotency key.

The planned navigation also includes Purchases, Quotes & Invoices, Reports and Settings. Those areas will be enabled in later vertical slices.

The standalone slice does not yet include purchasing, invoices, payments or synchronisation. The development API is unauthenticated and must not be used with real customer or financial data until the security and connected-operation slices are implemented. Back up the app-local SQLite file before moving or uninstalling a test workspace; there is no migration wizard yet.

