# SigmaOS-zfs-snapshots — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-zfs-snapshots` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** ZFS-style dataset snapshots with scheduled policies and retention.
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `zfs-snapshots` · Version `0.1.0` · Kind `storage` · Category `sigmaos`
- **Declared Maturity:** `Stable` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Unit tests passing
- **Next Milestone:** Integration with system profile
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 3 source file(s), 702 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `clap`, `env_logger`, `log`, `serde`, `serde_json`, `thiserror`
- **CI Workflows:** `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-snapshots.git` · Last Commit: `c72ee56 (2026-12-08) COMPONENT.toml: fill empty description from crate docs` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `zfs-snapshots`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Storage, Filesystems, Backup & Snapshots)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** btrfs-progs & OpenZFS (CoW snapshots, scrub & checksums); restic & BorgBackup (content-defined chunking & deduplication); cryptsetup / LUKS2 (Argon2id key derivation & dm-crypt).

- Never mutate live data in place without write-ahead/CoW staging and `fsync` durability barriers.
- Verify data integrity using cryptographic hashes (BLAKE3/SHA-256) on read-back and restore paths.
- Use memory-safe zeroizing buffers for encryption keys and passphrases; never log key material.
- Include corruption-injection and truncated-write recovery tests in the test suite.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Integration with system profile.

### 4.2 Architecture & Feature Roadmap (Storage, Filesystems, Backup & Snapshots)

1. Add CoW snapshot/restore workflows with content-defined chunking and end-to-end integrity scrubbing (btrfs/restic pattern).
2. Integrate Argon2id key derivation and zeroized key-handling for encrypted storage/backup paths.
3. Add automated corruption-injection and truncated-write recovery benchmarks in CI.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Next milestone:** Integration with system profile
- **Test evidence:** Unit tests passing
- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
