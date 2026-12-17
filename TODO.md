# TODO

## Hooks & Workflows

- [ ] Clean up `lefthook-rust.yml`: drop redundant `cargo check` from `pre-commit` (since `cargo clippy` already type-checks) or avoid Cargo target-lock contention under `parallel: true`.
- [ ] Broaden `glob` in `lefthook-rust.yml` (e.g., `"{*.rs,Cargo.toml,Cargo.lock}"`) and file triggers in `.pre-commit-hooks.yaml` (`types: [rust]` currently skips `Cargo.toml` / `Cargo.lock`-only edits) so dependency/feature edits don't bypass checks.
- [ ] Move `cargo-deny` in `.pre-commit-hooks.yaml` (and `lefthook-rust.yml`) to `pre-push` or document it as CI-only/optional when offline.
- [ ] Verify `actions/checkout@v5` vs `v4` in `.github/workflows/rust-ci.yml`.

## Flexibility & Features

- [ ] Add optional `--locked` support (e.g., `cargo-check-locked` / `cargo-test-locked` hooks or a `locked` input in `rust-ci.yml`) for projects with a committed `Cargo.lock`.
- [ ] Add `all-features` input (default `true`) to `rust-ci.yml` so crates with mutually exclusive features can opt out.
- [ ] Add `run-release-tests` input (default `true`) to `rust-ci.yml` so larger workspaces can skip duplicate release-mode test runs.
- [ ] Add optional `coverage` / `coverage-ratchet` reusable workflow or hook preset.

## Documentation

- [x] Add a "Prefer vendoring?" section to `README.md` showing how teams can copy `lefthook-rust.yml` or `rust-ci.yml` directly into their repo.
- [x] Document local prerequisites in `README.md` (`rustfmt`, `clippy`, `cargo-deny` binary, and `deny.toml`).
- [ ] Re-add the `Starter Template` link in `README.md` once `jilvin/rust-ai-starter` is published.

## Verification

- [x] Set up in-repo self-test (`.github/workflows/self-test.yml` + `tests/fixture-crate/`) covering `.pre-commit-hooks.yaml`, `lefthook-rust.yml`, and `rust-ci.yml`.
- [ ] Create `jilvin/rust-preflight-e2e` (`e2e.yml`) and add `E2E_DISPATCH_TOKEN` (fine-grained PAT with `Actions: write` on `rust-preflight-e2e`) to verify cross-repo visibility, `remotes:` git fetch, and `workflow_call` tag resolution once `rust-preflight` is pushed as a public repo and tagged.
