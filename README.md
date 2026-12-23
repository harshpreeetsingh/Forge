# Forge

Inspect local models and benchmark Ollama generation speed with repeatable prompts.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- list
cargo run -- bench qwen2.5:0.5b 3 "Explain a B-tree in one sentence"
```

Requires Ollama on localhost:11434 with the model already installed. First run includes cold start if unloaded. Compare wall time with engine throughput and load time. Reported size is disk space. No inference memory guarantees. Temperature zero and a 128-token output cap keep runs comparable.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
