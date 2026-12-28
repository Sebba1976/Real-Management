# User guide

The first workflow is available through Dashboard, Inventory and Customers & Suppliers. Add products with a unique SKU, opening quantity and AUD selling price; add customer or supplier contacts; use the search fields to filter records; select Edit to update a saved row; use Archive to hide it without deleting the database row.

For API mode, start PostgreSQL, set `DATABASE_URL`, run `cargo run -p real-management-api`, then build the frontend with `VITE_API_BASE_URL=http://127.0.0.1:8787`. The frontend will load and save products and parties through the Rust API. Use Receive on an inventory row to create an idempotent stock receipt. Reservation, release and issue endpoints are available to the next job/purchasing UI slices. The public GitHub Pages site remains a browser-local demonstration because GitHub Pages cannot host the Rust service or PostgreSQL.

Open Repair Jobs to create a customer-owned intake. Select a customer, describe the equipment, choose manufacturer serial, custom ID or explicit N/A, record the reported fault and create the job card. The Advance action records the next workflow status in the API history. The current UI requires API mode for job persistence; it does not alter sale stock.

The planned navigation also includes Purchases, Quotes & Invoices, Reports and Settings. Those areas will be enabled in later vertical slices.

This slice does not yet create stock ledger movements, jobs, purchase receipts, invoices or synchronised data. The development API is unauthenticated and must not be used with real customer or financial data until the security and connected-operation slices are implemented.

