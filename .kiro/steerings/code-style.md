# Steering: Rust Code Style

## Formatting
- `rustfmt` default config, max line width: 100
- Run `cargo fmt` before every commit
- Imports grouped: std → external → internal

## Naming
- `snake_case`: functions, variables, modules, files
- `PascalCase`: types, traits, structs, enums
- `SCREAMING_SNAKE_CASE`: constants, statics
- `kebab-case`: crate names, binary names

## Documentation
- `///` doc comments for all public API items
- No inline comments explaining obvious logic
- Reference external docs for complex algorithms: `// Ref: docs/REFERENCES.md#section`
- No TODO without an issue number: `// TODO(#42): description`

## Error handling
- `Result<T, E>` for all fallible operations
- Custom error enums per crate using `thiserror`
- No `unwrap()` or `expect()` in production code paths
- No `panic!()` outside of `#[cfg(test)]` blocks
- Propagate errors with `?`, never silently discard

## Testing
- Unit tests in `#[cfg(test)]` modules within `src/`
- Integration tests in `tests/` directory
- Property-based tests with `proptest` for ZK circuits and payment logic
- Coverage target: >80% per crate
- Test names: `test_<function>_<scenario>_<expected_result>`

## Async
- Use `tokio` for all async runtimes
- Prefer `tokio::select!` over nested futures
- Use `tokio::sync::mpsc` for inter-agent channels
- No blocking calls inside async functions (use `spawn_blocking`)

## Soroban-specific
- All contract storage keys as `#[contracttype]` enums
- `require_auth()` on every state-modifying function
- Emit events for every state transition
