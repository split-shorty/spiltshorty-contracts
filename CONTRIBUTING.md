# Contributing to splitshorty-contracts

Thank you for your interest in contributing.

## Development Setup

```bash
git clone https://github.com/split-shorty/splitshorty-contracts
cd splitshorty-contracts

# Rust 1.91 is pinned via rust-toolchain.toml — rustup will auto-install it
rustup target add wasm32-unknown-unknown
cargo test
```

## Workflow

1. Fork the repository and create a branch off `main`:
   ```bash
   git checkout -b feat/my-feature
   ```
2. Write code and tests. All new logic must have corresponding unit tests.
3. Run the full test suite — it must pass with zero failures:
   ```bash
   cargo test
   ```
4. Keep commits focused and descriptive. Use the conventional commit format:
   - `feat(contracts): ...` — new functionality
   - `fix(contracts): ...` — bug fixes
   - `test(contracts): ...` — test-only changes
   - `chore(contracts): ...` — build, deps, tooling
5. Open a pull request against `main` with a clear description of what changed and why.

## Code Style

- Run `cargo fmt` before committing.
- Address all `cargo clippy` warnings before opening a PR.
- Follow the checks-effects-interactions pattern for any function that transfers tokens.
- Every `require_auth()` call must come before any state mutation.

## Tests

- Unit tests live in `src/tests.rs`.
- Each new public function needs at least: one happy-path test, one error-path test.
- Use `#[should_panic]` for expected panics (the contract panics on all errors by design).
- Do not use external test infrastructure or mocking beyond the soroban-sdk testutils.

## Reporting Issues

Open a GitHub Issue with:
- A minimal reproduction (contract invocation sequence or test case).
- Expected vs. actual behavior.
- Rust and soroban-sdk version (`cargo pkgid soroban-sdk`).
