# fs-module-settings

FreeSynergy module `settings`: a SHEET module (`sheet/commands.toml`). It holds the kinds of the settings the objects host serves; today ONE kind: `grid-layout`, the layout a person gave a grid (columns hidden, moved, widened; a person overlay on the program's default, never written into the program's description; reset = delete of the own record). The crate `fs-settings-layout` holds the natives: the key `program/frontend/grid`, the check of the layout text on every write with `GridLayout::parse` of `fs-core-component`, and the reader that parses again. Rows run the sheet on the host of the kit (`crates/fs-settings-layout/tests/sheet.rs`).

The old kernel-shape crates of this repository (`fs-setting`, `fs-setting-service`, `fs-settings-rpc`) and their catalog files are retired in 0.14.0 (see the CHANGELOG): the settings of a person and the keys of programs follow on the sheet, kind by kind.

AI participation: written with Claude Sonnet 5.5.
