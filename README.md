# rust-preflight

Deterministic quality gates for Rust repositories—supporting **Lefthook**,
**pre-commit**, and **GitHub Actions** from a single versioned repository.
Designed to catch formatting, lint, dependency, and test regressions
automatically in both human and AI-assisted Rust workflows.

> **Status:** Early alpha (`v0.1.0-alpha.1`) — pin a release tag instead of `main`
> so your hooks and CI stay reproducible.

## Prerequisites

- **Rust toolchain components:** `rustfmt` and `clippy` (`rustup component add rustfmt clippy`)
- **Dependency checks (optional/CI):** [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny`) and a `deny.toml` in your repo root

## What Runs When

| Stage | Checks |
| --- | --- |
| **pre-commit** | `cargo check`, `cargo fmt --all -- --check`, `cargo clippy ... -D warnings`, `cargo deny check` |
| **pre-push** | `cargo test --workspace --all-targets --all-features`, `cargo test --doc --workspace --all-features` |
| **GitHub Actions CI** | `cargo fmt`, `cargo check`, `cargo clippy`, `cargo test` & doctests (Debug + Release), and `cargo-deny` |

> Local hooks omit Release-mode tests and verbose flags (`--verbose`, `--nocapture`) to keep commits and pushes fast and output concise; the pass/fail rules match CI.

## 1. Lefthook (Recommended for Rust)

Add `lefthook.yml` to your Rust project root:

```yaml
remotes:
  - git_url: https://github.com/jilvin/rust-preflight.git
    ref: v0.1.0-alpha.1
    configs:
      - lefthook-rust.yml
```

Install once:

```bash
lefthook install
```

## 2. pre-commit

Add `.pre-commit-config.yaml` to your Rust project root:

```yaml
repos:
  - repo: https://github.com/commitizen-tools/commitizen
    rev: v4.16.5
    hooks:
      - id: commitizen
        stages: [commit-msg]

  - repo: https://github.com/pre-commit/pre-commit-hooks
    rev: v6.0.0
    hooks:
      - id: check-yaml
      - id: check-json
      - id: check-toml
      - id: end-of-file-fixer
      - id: trailing-whitespace
      - id: check-added-large-files
        args: ["--maxkb=1000"]
      - id: check-merge-conflict
      - id: check-case-conflict

  - repo: https://github.com/jilvin/rust-preflight
    rev: v0.1.0-alpha.1
    hooks:
      - id: cargo-check
      - id: cargo-fmt
      - id: cargo-clippy
      - id: cargo-deny
      - id: cargo-test
      - id: cargo-test-doc
```

Install once:

```bash
pre-commit install --hook-type pre-commit --hook-type commit-msg --hook-type pre-push
```

## 3. GitHub Actions (Reusable Workflow)

> **Why `.github/workflows/`?** [GitHub Actions reusable workflows](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows) (`on: workflow_call`) must live directly inside `.github/workflows/` to be callable via `uses:`. Because `rust-ci.yml` only triggers on `workflow_call`, GitHub does not run it automatically on pushes or PRs to this repository.

Add `.github/workflows/ci.yml` to your Rust project:

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  rust:
    uses: jilvin/rust-preflight/.github/workflows/rust-ci.yml@v0.1.0-alpha.1
```

Inputs:
- `run-deny` (default: `true`) — runs `EmbarkStudios/cargo-deny-action@v2`
  (requires `deny.toml`).
- `deny-warnings` (default: `true`) — sets `RUSTFLAGS=-D warnings`.
- `working-directory` (default: `.`) — directory containing `Cargo.toml` (for monorepos).

## Prefer Copying / Vendoring?

By default, the setups above **reference** this repository remotely (pinned to a release tag). If you prefer to copy the configs directly into your own repository instead:

- **Lefthook:** Copy `lefthook-rust.yml` into your repo root as `lefthook.yml` — it works as-is without `remotes:`.
- **pre-commit:** `.pre-commit-hooks.yaml` is a hook-provider manifest, not a `.pre-commit-config.yaml`. To vendor without referencing this repo, move the hook definitions under `repos: - repo: local` in your `.pre-commit-config.yaml`.
- **GitHub Actions:** Copy `.github/workflows/rust-ci.yml` to `.github/workflows/ci.yml`, replace `on: workflow_call:` with `on: [push, pull_request]`, and replace `${{ inputs.* }}` expressions with your desired values.
