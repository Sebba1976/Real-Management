## Real Management v0.18.0

This release improves the inventory layout and Windows update path.

- Inventory now adapts to narrower desktop windows without a horizontal scrollbar.
- Edit has its own button; Receive, Reserve, Release, Issue, History and Archive are grouped under Actions.
- Windows releases now publish MSI only, using Windows Installer in-place upgrades and avoiding the NSIS uninstall-choice flow.
- Existing records and SQLite workspace data are preserved.
- No database migration is required.

Windows MSI is included as an unsigned test package.

## Real Management v0.17.0

This feature release adds a six-image product gallery.

- Add up to six JPEG, PNG or WebP images per product.
- View saved images in a gallery when editing the product.
- The first image remains the primary catalogue thumbnail.
- SQLite and PostgreSQL enforce the six-image limit server-side.
- Existing product photos and workspace data are preserved.
- No database migration is required.

Windows installers are included as unsigned test packages.

## Real Management v0.16.2

This patch rebuilds the standalone Windows app with the product-photo IPC fix and corrects the reservation-release IPC argument.

- Product photo list and upload use the required `productId` argument.
- Reservation release uses the required `reservationId` argument.
- Existing product, photo, reservation and SQLite data are preserved.
- No database migration is required.

Windows installers are included as unsigned test packages.

## Real Management v0.16.1

This patch fixes product photo loading and saving in the standalone Windows app by correcting the Tauri IPC argument name.

- Existing product photo data is preserved.
- No database migration is required.

Windows installers are included as unsigned test packages.

## Real Management v0.16.0

This maintenance release protects standalone desktop data during Windows updates.

- The update checker now selects the MSI first for an in-place update and uses the NSIS EXE only if no MSI is available.
- The SQLite workspace is stored outside the installed program's local cache.
- Existing workspaces are copied forward once on first launch without overwriting a newer workspace.
- Backup and update guidance has been clarified.

Windows installers are included as unsigned test packages. Existing data is preserved when the previous workspace remains available; restore from backup if an earlier uninstall already removed it.

## Real Management v0.15.0

This release adds inventory movement history for audit and troubleshooting.

- Select History on an inventory row to inspect ledger entries.
- View movement type, signed quantity, location, source reference and UTC timestamp.
- The view is read-only and does not alter existing stock or reservations.

Windows installers are included as unsigned test packages. No database migration is required.

## Real Management v0.14.0

This Windows release adds a compact What's new? panel, an in-app Help and task guide, and working release/installer actions from Settings.

- Added offline-capable Settings help covering the current workflows.
- Added What's new? access without adding feature-specific labels to the main workspace.
- Fixed View release and Windows installer actions in the Tauri desktop app.
- Added Install update, which opens the official installer for user-controlled installation.

Windows installers are included as unsigned test packages. Existing local SQLite data is preserved. Android and interactive installed-app testing remain untested.

## Real Management v0.13.0

The standalone Windows application now supports internal refurbishment jobs and business media.

- Create internal refurbishment job cards against catalogue products.
- Track refurbishment status separately from customer-owned repair jobs.
- Add validated photos to products.
- Configure and display the company logo.

Windows installers are included as unsigned test packages. Browser deployment remains the shared frontend hosted on GitHub Pages; the Rust/SQLite authority is packaged in the desktop installers.
