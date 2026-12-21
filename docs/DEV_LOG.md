# Development log

## 2026-12-22 — v0.2.1 — Local build asset path fix

- **Scope:** Make the built frontend render when `dist/index.html` is opened directly from a local file URL.
- **Files:** `apps/frontend/vite.config.ts`, `apps/frontend/package.json`, `apps/frontend/package-lock.json`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`.
- **Rationale:** The default root-relative Vite asset URLs resolved to `file:///F:/assets/...` and were blocked, producing a white screen in the local preview.
- **Behaviour:** Vite now emits relative asset URLs (`./assets/...`), preserving normal browser hosting while supporting packaged/local index files.
- **Migration/data impact:** None; no database or stored data exists.
- **Verification:** `npm ci`, `npm run check`, `npm run build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` passed. The shared local file browser page rendered successfully without failed asset requests.
- **Rollback:** Revert the release commit; no data rollback is required.
- **DOCX:** `docs/DEV_LOG.docx` export remains pending because no document-generation workflow is present.
- **Release:** Expected URL `https://github.com/Sebba1976/Real-Management/releases/tag/v0.2.1`; publication must be verified separately.

## 2026-12-22 — v0.2.0 — Phase 1 foundation started

- **Scope:** Establish the initial Rust workspace/domain boundary and shared Svelte/Vite frontend shell.
- **Files:** `Cargo.toml`, `crates/domain/`, `apps/frontend/`, `.gitignore`, `README.md`, `docs/ARCHITECTURE.md`, `docs/DATA_MODEL.md`, `docs/USER_GUIDE.md`, `CHANGELOG.md`.
- **Rationale:** The repository previously contained only product and engineering requirements. A small build-oriented foundation is required before vertical business slices can be added safely.
- **Behaviour:** The frontend renders a non-mutating foundation status page. The domain crate records the explicit initial weighted-average policy for interchangeable stock and keeps specific identification available for tracked units.
- **Migration/data impact:** No database, migration or production data exists; no data migration is required.
- **Verification:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` passed. `npm ci`, `npm run check` and `npm run build` passed for the frontend; the check reported 0 errors and 0 warnings and the build produced `apps/frontend/dist`. Windows, browser and Android runtime smoke tests remain untested. GitHub CLI is not installed, and the initial sandboxed `git fetch` could not write `.git/FETCH_HEAD`.
- **Assumptions:** Version `0.2.0` is the next unused backwards-compatible foundation release after `v0.1.0`. The API, persistence, synchronisation and Tauri wrapper will be introduced in subsequent targeted slices.
- **Rollback:** Use a history-preserving revert of the release commit. No database rollback is needed.
- **DOCX:** `docs/DEV_LOG.docx` export is pending because no document-generation workflow is present in the repository.
- **Release:** To be filled after commit, tag, push and GitHub Release verification.

