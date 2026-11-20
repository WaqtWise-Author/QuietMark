set windows-shell := ["pwsh", "-NoProfile", "-Command"]

mod arto 'crates/arto'
mod frontend

[private]
default:
    @just --list

setup: frontend::setup
fmt: arto::fmt frontend::fmt
fmt-check: arto::fmt-check frontend::fmt-check
check: frontend::assets arto::check frontend::check
test: frontend::assets arto::test frontend::test
verify: fmt-check check test
ci: verify arto::doc
clean: arto::clean frontend::clean
[windows]
build: frontend::assets arto::build
[windows]
standalone: frontend::assets arto::standalone
[windows]
verify-bundle: arto::verify-bundle
[windows]
portable:
    pwsh -NoProfile -File platform/windows/prepare-portable.ps1
[windows]
open: arto::open

[windows]
dev: frontend::assets
    pwsh -NoProfile -File platform/windows/dev.ps1
