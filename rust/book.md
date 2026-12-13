# Version commands

`rustc --version`
`rustup --version`
`cargo --version`

# Update Rust toolchains

`rustup update`

# Compile as single script

Generate binary. Can package imports.

`rustc <file>.rs`

---

# Cargo

- Compile and run: `cargo run`
- Compile debug: `cargo build`
- Compile production: `cargo build --release`
- Check code is fine: `cargo check`
- Delete library binaries and `target/`: `cargo clean`
- Create new project: `cargo new <name>`
- Update dependencies: `cargo update`
- Create docs: `cargo doc --open`
