# AGENTS.md

Instructions and workflow rules for AI coding agents working on **Simple Seismic Viewer**.

## 1. Project Overview & Build Commands

- **Repository**: `Simple Seismic Viewer` (`simple-seismic-viewer`, formerly `ViscopuppyViewer`) — cross-platform 2D/3D/4D seismic data viewer written in Rust with `eframe`/`egui` (`edition = "2021"`).
- **Standard Verification Commands** (run before handing over any stage or commit):
  - `cargo check`
  - `cargo test`
  - `cargo clippy --all-targets`
- **No Local Docker Builds**: **NEVER** run Docker builds (`docker build`, `make` Docker targets, or Docker-based release scripts) locally—they place heavy load on the host system. Dockerfiles may be edited when required, and Docker builds are verified manually by the user during the manual testing gate.

## 2. Issue Tracking & Wayfinder Workflow

- **Issue Tracker**: Local Gitea (`http://localhost:3000/murellos/ViscopuppyViewer`).
- **CLI Usage**: Always invoke `/opt/homebrew/bin/tea --login localhost:3000 --repo murellos/ViscopuppyViewer` (do not rely on `tea` being in default `PATH` or auto-discovering the login).
- **Wayfinder Structure**:
  - Large multi-stage initiatives are organized under a canonical **Wayfinder Map** issue (`wayfinder:map`) with child tickets labelled `wayfinder:task`, `wayfinder:research`, `wayfinder:grilling`, or `wayfinder:prototype`.
  - Always refer to issues by their **title with link** (e.g. `[Stage 1: ...](#7)`), never by bare `#N` numbers alone.
  - Claim an issue by assigning it (`--add-assignees`) before starting work.
  - Keep the Wayfinder Map's `Decisions so far`, `Not yet specified`, and `Out of scope` sections accurate as tickets resolve.

## 3. Mandatory Stage-by-Stage Development & Approval Gate

1. **One Stage / Issue at a Time**: Implement strictly one stage or issue at a time on the designated feature branch (e.g. `hpc`).
2. **Automated Verification First**: Verify the stage with `cargo check`, `cargo test`, and `cargo clippy --all-targets` before presenting it to the user.
3. **Mandatory Manual Testing Gate**: After automated checks pass, **STOP** and present a concrete **Manual Testing Checklist** to the user.
4. **No Premature Commits**: **NEVER** create git commits for feature code or proceed to the next stage until the user has manually tested and given **explicit approval**.

## 4. Commits & Changelog Rules (After User Approval)

Once the user approves a tested stage:

1. **Atomic Per-Feature Commits**:
   - Create **separate atomic commits for each individual feature / logical unit** (do not lump an entire multi-feature stage into one commit unless it is truly a single logical feature).
   - Follow **Conventional Commits** (`feat:`, `fix:`, `refactor:`, `perf:`, `docs:`, `chore:`) and reference the Gitea issue (e.g. `Refs #7` or `Closes #7`).
2. **Update `CHANGELOG.md`**:
   - Document notable user-facing changes under `## [Unreleased]` in `CHANGELOG.md` following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and existing project conventions (including `(Issue #N)` references).
3. **Close & Update Tracker**:
   - Post a resolution summary comment on the Gitea issue, close it via `/opt/homebrew/bin/tea issues close`, and update the Wayfinder Map's `Decisions so far`.

## 5. Security & Repository Hygiene

- **Never** commit secrets, API tokens, SSH keys, cloud credentials, local cache files (`.idx`, disk cache directories), or large seismic datasets (`.sgy`, `.segy`, `.zarr`, `.mdio`).
- Respect environment and sandbox boundaries; use documented CLI paths (`/opt/homebrew/bin/tea`) without workarounds.
