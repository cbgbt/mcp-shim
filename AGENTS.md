# AGENTS.md

Development guide for agents working on this codebase.

**Before committing, always run `make check`.**

## Quick Reference

```bash
make format   # Auto-format all code
make check    # Run all checks (test + lint + format-check) - ALWAYS RUN BEFORE COMMITTING
make integ    # Run integration tests (requires network)
```

If you must use cargo, run ALL cargo commands with '-q' for quiet -- only emits tokens on error/warning.

## Project Structure

```
src/
├── lib.rs           # Core shim logic: run(), stdio forwarding, signal handling
└── main.rs          # CLI entry point
tests/
└── integration.rs   # Integration tests (#[ignore])
```

### Module Responsibilities

- `lib.rs`: Spawns child process in its own process group, forwards stdio, kills process group on stdin EOF or signal
- `main.rs`: Parses args and calls `mcp_shim::run()`

### File Size Lint

Modules should stay under 500 lines.
This is checked by `make check`.
Overrides can be added to scripts/lint_loc.py with justification.

## Code Style

- See `docs/style/rust-design.md` when creating new types or modules
- See `docs/style/rust-impl.md` when implementing functions
- snafu for errors (with `#[snafu(module)]`), bon for builders
- Conventional commits: `feat: description` or `fix: description`

## Error Handling

- Use snafu context selectors imported inside functions: `use error_name::*;`
- Display messages describe what failed, not how to fix it
