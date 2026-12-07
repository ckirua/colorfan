# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

- Packaging: releases also attach `colorfan_amd64.deb` — a version-free alias of
  the `.deb`, installable via `releases/latest/download/`.

## [0.3.1] — 2026-12-07

- Added: `--version` / `-V` flag printing the installed version.

## [0.3.0] — 2026-12-07

- Added: cargo-dist automated releases — pushing a `vX.Y.Z` tag builds the static musl binary, a shell installer (`colorfan-installer.sh`), SHA256 checksums, and a source tarball, then publishes the GitHub Release with notes generated from this changelog.
- Added: `.deb` package (amd64, `Depends: openrgb`) attached to every release.
- Added: CI workflow — rustfmt, clippy (`-D warnings`), and tests on every push/PR.
- Changed: README install section now leads with the curl installer and `.deb`; codebase formatted with `cargo fmt`; `sdk.rs` test module moved to end of file (clippy `items_after_test_module`).

## [0.2.0] — 2026-12-07

- Add `colorfan --off` to turn off every zone on the configured device without a TUI and persist black after success.
- Include a systemd user service for boot-time off with lingering; document the firmware/POST limitation.

## [0.1.0] — 2026-10-21

Initial release of **colorfan**, a small TUI for setting ASUS Aura / ARGB colors via OpenRGB.

### Highlights

- **TUI** — Ratatui-based interface for zones, presets, and hex color entry; non-blocking applies with spinner feedback
- **OpenRGB SDK** — Prefer the OpenRGB SDK server for fast per-zone applies (`UpdateZoneLEDs`); fall back to the OpenRGB CLI when needed
- **XDG config** — Runtime config under `~/.config/colorfan` (see `colorfan.toml.example`)
- **Zones** — Select individual zones or all zones; track last-known colors for CLI multi-zone re-apply
- **Docs** — README plus machine-specific wiring notes in `docs/HARDWARE.md`
