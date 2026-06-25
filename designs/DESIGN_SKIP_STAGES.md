# Design Document: Stage Skipping and Stage Listing

This document outlines the design for adding a feature to `sashiko` that allows skipping specific AI review stages during a review, as well as a CLI command to list all available stages.

## 1. Objectives
*   Allow users to skip specific stages (1-11) when running reviews locally or submitting them to the server.
*   Provide a CLI command `sashiko-cli list-stages` to display all available stages with their names, descriptions, and types (Analysis vs. Consolidation).
*   Implement this feature end-to-end: CLI -> API -> Database -> Reviewer Daemon -> AI Worker.

## 2. Proposed Changes

### 2.1. Core Stage Metadata
We will define a structured representation of stages in `src/lib.rs` so that both the CLI and the library can access stage metadata (numbers, names, descriptions).

```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StageInfo {
    pub number: u8,
    pub name: &'static str,
    pub description: &'static str,
    pub is_analysis: bool,
}

pub static STAGES: &[StageInfo] = &[ ... ];
```

### 2.2. CLI Changes (`sashiko-cli`)
*   **New Command**: `sashiko-cli list-stages`
    *   Prints a formatted table or list of all stages in `STAGES`.
*   **New Flags**:
    *   Add `--skip-stages <STAGES>` to `submit` and `local` subcommands.
    *   Accepts a comma-separated list of stage numbers (e.g., `--skip-stages 4,5,6`).
    *   Parsed as `Option<Vec<u8>>`.
*   **Subprocess Propagation**:
    *   In `handle_local` (cold start path), if `--skip-stages` is provided, propagate it to the `sashiko-review` subprocess as `--skip-stages <comma-separated-list>`.

### 2.3. API Changes (`sashiko-api`)
*   Update `SubmitRequest` variants (`Inject`, `Remote`, `RemoteRange`, `Thread`) in `src/api.rs` to include `skip_stages: Option<Vec<u8>>`.
*   Update the submit handlers to extract `skip_stages` and pass it to the database when creating the patchset.

### 2.4. Database Changes
*   **Schema**: Add `skip_stages TEXT DEFAULT NULL` to the `patchsets` table in `src/schema.sql`.
    *   We will store the skipped stages as a comma-separated string (e.g., `"4,5,6"`) for simplicity.
*   **Migration**: Update `Database::migrate` in `src/db.rs` to automatically add the `skip_stages` column if it is missing.
*   **CRUD**:
    *   Update `create_patchset` and `create_fetching_patchset` signatures and queries to accept and insert `skip_stages`.
    *   Update `PatchsetRow` struct to include `pub skip_stages: Option<String>`.
    *   Update all `SELECT` queries that return `PatchsetRow` to include the `skip_stages` column.

### 2.5. Reviewer Daemon (`sashiko-reviewer`)
*   In `review_patchset_task`, extract `skip_stages` from `PatchsetRow` and parse it back into `Option<Vec<u8>>`.
*   Pass `skip_stages` to `run_review_tool`.
*   In `run_review_tool`, if `skip_stages` is `Some`, append `--skip-stages <list>` to the `review` binary arguments.

### 2.6. Review Binary (`sashiko-review`)
*   Update `Args` in `src/bin/review.rs` to accept `--skip-stages <STAGES>` (comma-separated, parsed as `Option<Vec<u8>>`).
*   Pass `skip_stages` to `WorkerConfig`.

### 2.7. AI Worker (`sashiko-worker`)
*   Update `WorkerConfig` and `Worker` in `src/worker/prompts.rs` to include `skip_stages: Option<Vec<u8>>`.
*   In `Worker::run`:
    *   **Stages 1-7 (Analysis)**: If a stage is in `skip_stages`, skip spawning its future in the concurrent loop.
    *   **Stage 8 (Deduplication)**: If Stage 8 is skipped, bypass the AI call and copy `all_concerns` directly to `deduplicated_concerns` (and same for dismissed concerns).
    *   **Stage 9 (Conflict Resolution)**: If Stage 9 is skipped, bypass the AI call and copy `deduplicated_concerns` directly to `conflict_resolved_concerns`.
    *   **Stage 10 (Verification)**: If Stage 10 is skipped, bypass the AI call and convert `conflict_resolved_concerns` directly to `findings` (assigning a default severity of `"medium"` and carrying forward locations).
    *   **Stage 11 (Report Generation)**: If Stage 11 is skipped, bypass the AI call and set `review_inline_text` to an empty string (or a minimal placeholder).

## 3. Step-by-Step Implementation Plan

1.  **Stage 1: Core Representation & Settings**
    *   Define `StageInfo` and `STAGES` in `src/lib.rs`.
2.  **Stage 2: Database Schema & Migration**
    *   Update `src/schema.sql` and implement migration in `src/db.rs`.
    *   Update `PatchsetRow` and CRUD methods in `src/db.rs` to handle `skip_stages`.
    *   Update all unit tests in `src/db.rs` to pass `None` for `skip_stages` (we can reuse our Python script to automate this!).
3.  **Stage 3: API & Event Propagation**
    *   Update `SubmitRequest` in `src/api.rs` and propagate `skip_stages` to the DB.
    *   Update `ParsedArticle` and events if necessary (or just pass it directly from API to DB).
4.  **Stage 4: CLI Flags & Subprocess**
    *   Add `--skip-stages` to `sashiko-cli` subcommands.
    *   Implement `sashiko-cli list-stages`.
    *   Update `handle_local` to forward the flag.
5.  **Stage 5: AI Worker & Review Binary**
    *   Update `src/bin/review.rs` to accept and pass the flag.
    *   Update `WorkerConfig` and `Worker` in `src/worker/prompts.rs`.
    *   Implement skip logic in `Worker::run` for all stages (1-11).
    *   Update all unit tests in `prompts.rs` to pass `None` for `skip_stages`.
6.  **Stage 6: Reviewer Daemon**
    *   Update `src/reviewer.rs` to extract `skip_stages` and pass it to `run_review_tool`.
    *   Update all test calls in `src/reviewer.rs` (we can reuse our Python script!).
7.  **Stage 7: Verification**
    *   Run `cargo check` and `make check-pr` to ensure everything compiles and passes.
    *   Verify locally with `sashiko-cli local --skip-stages 4,5`.
