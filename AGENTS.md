# soundcheck

A CLI that checks a website **on localhost, before it goes live**.

The main problem: Google's Rich Results Test only works on public URLs, so schema markup can't be checked until the site is published. soundcheck catches those problems locally and in CI.

## How to work in this repo

- **Follow `PLAN.md`.** Work on one PR at a time, in order, and follow the "Rules for every PR" section there.
- Before starting, check which PRs are already merged (`gh pr list --state all`) and pick the next one.
- After opening a PR, **stop and wait for my review**. Don't start the next one.
- Stay inside the PR's scope. Put anything else under "Follow-ups" in the PR description.

## Never

- Never weaken, skip or delete a test, or change its expectation, to make code
  pass. See docs/testing.md.
- Never use a workaround to get around a rule, a test, a review step or an
  approval in this file.
- Never create Git commits or push. The repository owner does that.
- Never add `.env` files, credentials or secrets to Git. Never print secrets
  from `.env` files.

## Ask first

Stop and ask before:

- Following a rule here or in docs/ when it conflicts with the best-practice
  design. Explain the conflict and the options, and recommend one.

## Planning and handoff

- When asked to plan implementation work, first ask whether to continue on the
  current branch or create a new one from the latest `main`
  (e.g. `feat/profile-form`, `fix/checkout-validation`).

## Architecture

- **Rust** is the main CLI: arguments, fetching, extracting JSON-LD and meta tags, rules, output.
- **TypeScript** (later, PR 12+) is an optional helper in `renderer/` using Playwright and axe-core. Rust runs it with `node`, and it returns JSON on stdout. The CLI must keep working without Node.
- Google's rules are kept as **data** (`rules/google.toml`), not hard-coded.
- Each check is a rule implementing a `Rule` trait, like ESLint rules.

## Commands

```sh
cargo run -- fixtures/product.html     # run against a file
cargo run -- http://localhost:8000/x   # run against a URL
cargo test                             # tests
cargo fmt && cargo clippy -- -D warnings
```

## Current state

Single `src/main.rs` with: clap args, blocking reqwest fetch, scraper for JSON-LD blocks, serde_json parsing, `Severity` enum and `Issue` struct, one Product rule (`name` required), error count and exit code 1 on errors.

Next: PR 1 in `PLAN.md`.
