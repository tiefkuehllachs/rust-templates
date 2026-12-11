# {{project-name}}

{{description}}

## Use

```toml
[dependencies]
{{project-name}} = { path = "../{{project-name}}" }
```

```rust
let title = {{crate_name}}::title_case("hello world");
```

## Develop

```
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

`cargo doc --open` shows the documentation.
