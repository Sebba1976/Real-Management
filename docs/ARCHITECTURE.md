# Architecture

## Phase 1 decisions

Real Management uses a shared web UI and a Rust domain/backend rather than separate business implementations per platform.

| Boundary | Responsibility | Phase 1 status |
| --- | --- | --- |
| `crates/domain` | Platform-neutral types and business policies | Created |
| `apps/frontend` | Responsive TypeScript/Svelte/Vite UI, usable in browser and Tauri | Shell created |
| `apps/api` | Versioned Axum/Tokio HTTPS JSON API | Planned next slice |
| `crates/persistence` | SQLx adapters for PostgreSQL authority and SQLite local mode | Planned |
| `crates/sync` | Outbox, cursors, acknowledgements and conflict workflows | Planned |
| `apps/desktop-mobile` | Tauri 2 Windows/Android wrapper and platform adapters | Planned |

The authoritative online store will be PostgreSQL. Native local-only mode will use SQLite, while browser caches will use IndexedDB. Clients will never receive database credentials. Online writes will be validated and authorised server-side.

## Cross-cutting rules

- UUIDs identify records; human-readable document numbers are separate values.
- UTC timestamps are stored and business-local time is used for display.
- Money, tax and quantities use fixed-point decimal representations and retain currency.
- Historical documents snapshot customer, address, pricing and resolved tax values.
- Stock is an auditable movement ledger. Available stock is serviceable on-hand less active reservations.
- Offline allocations are provisional until server confirmation; financial and globally constrained actions require connectivity in connected mode.

## Platform proof plan

The frontend shell is designed to render in a browser and is suitable for Tauri packaging. Windows and Android Tauri builds are not claimed as verified in this release because the native wrapper and platform toolchains have not yet been added. Before Phase 1 is closed, add the wrapper, run a Windows smoke build, and document Android SDK/NDK and plugin capability checks for printing, camera and secure storage.

