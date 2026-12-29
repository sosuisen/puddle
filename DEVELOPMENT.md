# Development

The design is in [docs/architecture.md](docs/architecture.md).
The feature list is in [docs/features.md](docs/features.md).

## Checks

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
cargo test --workspace
```

- Clippy and rustdoc must give no warnings.
- Clippy fails when a public function has no `# Errors` or no `# Panics` section.

## Coverage and mutation testing

Install the tools once.

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
cargo install cargo-mutants --locked
```

```
cargo cov            # a table per file
cargo cov --html     # a report per line in target/llvm-cov/html/index.html
cargo mutants --list # the list of mutants
```

- `cargo cov` fails when the line coverage is below 90%.
- Only `puddle-core` is measured. `puddle` is the Freya shell. It opens a window, draws on the screen, and reads the screen color and the cursor from the OS. No ordinary test can run it. It is left out of both the coverage and the mutation testing.
- Run the mutation testing in parts of 20 mutants or fewer. Shard numbers start at 0: `cargo mutants --shard 0/30 --sharding round-robin`.
