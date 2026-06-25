# Design Document: Output Style Switch (--output-style)

## Motivation
Sashiko currently generates review reports tailored strictly for the Linux Kernel Mailing List (LKML). This format (referred to as `lkml`) requires plain text, rigid inline quoting using `>`, specific headers (`commit`, `Author`, etc.), and wrapped lines. 

However, users also want to use Sashiko in modern web-based workflows, such as GitHub Pull Request comments. For these platforms, a Markdown-based format (referred to as `md`) is highly preferred. The `md` style should:
- Render nicely on GitHub (using markdown headers, bullet points, etc.).
- Be more terse and direct (avoiding formal email greetings like "Dear..." or signatures).
- Relax the rigid inline quoting requirement.
- Use triple backticks (```c, ```diff) for code snippets and suggested fixes.
- Bypass the LKML-specific format validation checks (which reject markdown and require email headers) and use a validation routine tailored for Markdown.

To support this, we will introduce a `--output-style={lkml,md}` switch to toggle the formatting prompts and validation checks throughout the review pipeline.

## Design

### 1. Core Representation
We will define an `OutputStyle` enum in `src/lib.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputStyle {
    Lkml,
    Md,
}
```

This enum will implement `Display` and `FromStr` for easy conversion.

### 2. Configuration & Settings
We will add `output_style` to `ReviewSettings` in `src/settings.rs` so that users can configure a default style in `Settings.toml`:

```toml
[review]
output_style = "lkml"  # Options: "lkml", "md". Defaults to "lkml".
```

### 3. Database Changes
To preserve the requested output style for asynchronous reviews processed by the background worker, we will extend the `patchsets` table:
- Add `output_style TEXT DEFAULT 'lkml'` to `patchsets` table in `src/schema.sql`.
- Add an automatic migration step in `src/db.rs`'s `migrate` function using `try_add_column` to safely upgrade existing databases.
- Update `PatchsetRow` in `src/db.rs` to include `output_style: Option<String>`.

### 4. API & Ingestion Changes
We will propagate the requested style from the client submission to the database:
- Update `SubmitRequest` in `src/api.rs` to include an optional `output_style` field for all variants (`Inject`, `Remote`, `RemoteRange`, `Thread`).
- Update `create_fetching_patchset` and `create_patchset` in `src/db.rs` to accept and persist `output_style`.
- For `Inject` (mbox submission), update `Event::RawMboxSubmitted` and `ParsedArticle` to carry `output_style` from the API to `process_parsed_article`, which will then persist it via `create_patchset`.
- For remote fetches, `create_fetching_patchset` will persist it immediately in the placeholder. When the fetcher finishes and calls `create_patchset` with `output_style: None`, the database update logic will preserve the existing style in the placeholder.

### 5. CLI Changes
We will expose the option to the user in `sashiko-cli`:
- Add `--output-style` (which accepts `lkml` or `md`) to `sashiko-cli submit` and `sashiko-cli local` subcommands.
- Pass this option down to the worker.

### 6. Review Worker Execution
The background worker needs to receive the style:
- The daemon `Reviewer` (`src/reviewer.rs`) reads `output_style` from the `PatchsetRow` (falling back to settings if `None`) and passes it to `run_review_tool`.
- `run_review_tool` appends `--output-style <style>` when spawning the `review` binary.
- The `review` binary (`src/bin/review.rs`) parses `--output-style` and passes it via `WorkerConfig` to the `Worker`.
- For local execution (`sashiko-cli local`), `sashiko-cli` will directly append `--output-style` when spawning the `review` subprocess.

### 7. Prompt Registry & Stage 11 Customization
The formatting and validation happen in Stage 11:
- We will update `PromptRegistry::get_stage_prompt` in `src/worker/prompts.rs` to accept `OutputStyle`.
- For Stage 11, if `OutputStyle::Md` is selected, we will return a new, markdown-specific prompt that instructs the LLM to generate a terse, markdown-formatted report using triple backticks for code and omitting formal greetings.
- We will conditionally append `markdown-template.md` (if it exists in the prompts directory) instead of `inline-template.md`.

### 8. Output Style Validation
We will implement conditional validation in the worker:
- Define `validate_md_format(content: &str)` in `src/worker/prompts.rs` which performs basic checks suitable for markdown (e.g., ensuring it's not empty, and optionally validating markdown structure) and bypasses the rigid LKML checks.
- In `Worker::run` (Stage 11), use `validate_md_format` if the output style is `Md`, and `validate_inline_format` if the style is `Lkml`.
