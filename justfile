set windows-shell := ["pwsh", "-NoProfile", "-Command"]

mod quietmark 'crates/quietmark'
mod frontend

[private]
default:
    @just --list

setup: frontend::setup
fmt: quietmark::fmt frontend::fmt
    cargo fmt --manifest-path tools/tab-model-tests/Cargo.toml --all
fmt-check: quietmark::fmt-check frontend::fmt-check
    cargo fmt --manifest-path tools/tab-model-tests/Cargo.toml --all --check
check: frontend::assets quietmark::check frontend::check
    cargo clippy --manifest-path tools/tab-model-tests/Cargo.toml --all-targets --locked -- -D warnings
test: frontend::assets quietmark::test frontend::test
    cargo test --locked --manifest-path tools/tab-model-tests/Cargo.toml --no-fail-fast
verify: fmt-check check test
ci: verify quietmark::doc
clean: quietmark::clean frontend::clean
[windows]
build: frontend::assets quietmark::build
[windows]
standalone: frontend::assets quietmark::standalone
[windows]
verify-bundle: quietmark::verify-bundle
[windows]
portable:
    pwsh -NoProfile -File platform/windows/prepare-portable.ps1
[windows]
open: quietmark::open

[windows]
dev: frontend::assets
    pwsh -NoProfile -File platform/windows/dev.ps1
