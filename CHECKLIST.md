# Open work - fs-module-settings

The cards of the retired kernel-shape crates are gone with the code (the history keeps them); new work is a new kind on the sheet, with its rows.

- [ ] 29.12. Grid layout: the service word that calls `fs-settings-layout::create_fields` / `update_fields` through `module_write_create` / `module_write_update` (the natives are here and proven on the host rig); the compositor reads the record and applies `GridLayout::apply` before the scene (C11); stored ids that no longer exist are ignored by `apply` (log once at the reader).
- [ ] 29.12. Land head: remove `.fs/ci-patch.toml`, the registry lock, the sparse index line of `.cargo/config.toml`, the tool pins of the callers (CI-only commits of the branch carry them).
- [ ] 29.12. Next kinds of the sheet (the settings of a person live in the me object; the keys that programs declare): own cut, one kind at a time.
- [ ] 29.12. Card for the retirement list of `fs-kernel-starter` (frozen): "uses retired fs-settings-rpc 0.12.0 and the dev-dependency fs-setting-service (test only)"; the card is added in that repository by its owner.
- [ ] 30.12. The key of a grid layout (`program/frontend/grid`) is defined ONCE in `fs_compositor_component::grid_layout::{GridKey, KeyProblem, PART_MOST, program_word}` (crate fs-compositor-component, repo fs-compositor). In the wave of the crate move: drop `key_of` in `fs-settings-layout`, use `GridKey` (and `program_word` for the program part), and switch the dependency `fs-core-component` -> `fs-compositor-component` at the version the compositor owner names after its release.
