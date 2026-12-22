# Changelog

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

