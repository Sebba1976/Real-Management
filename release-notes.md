## Real Management v0.11.0

Desktop-first inventory allocation is now available in the standalone Windows application.

- Reserve available stock against a purpose or reference.
- Release unused reservations without deleting history.
- Issue stock fully or partially, with idempotent retries.
- Show on-hand, reserved and available quantities from the SQLite ledger.
- Keep the PostgreSQL API behaviour aligned for future connected deployments.

Windows installers are included as unsigned test packages. Browser deployment remains the shared frontend hosted on GitHub Pages; the Rust/SQLite authority is packaged in the desktop installers.
