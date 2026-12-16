# Tao compatibility facade

Dioxus 0.7 pins `tao` to the `0.34.x` semver range. That release line predates
the Windows input-lock deadlock fix merged in tauri-apps/tao#1215 and released
in `tao 0.36.0`.

This package keeps the `tao 0.34.8` package version required by Dioxus while
re-exporting the public API from the fixed `tao 0.36.0` crate. The facade
forwards the old feature names and preserves `tao 0.34.8`'s default features
(`rwh_06` and `x11`). It contains no copied upstream implementation.

When Dioxus raises its own `tao` requirement to `0.36` or later, remove this
patch and the facade together.
