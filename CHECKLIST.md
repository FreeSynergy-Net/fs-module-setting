# Open work – fs-module-setting

These are the open items for this repo, moved here from the program checklist.

- [ ] Settings have no catalog as data yet (only commands and forms, no de/en texts), which blocks the open-when-open setting.
- [ ] Changelog of fs-settings and planning must mention that the person pin change brings new person code (types, texts, tiles, capnp).
- [ ] Owner argument for SettingsCore::new comes with the settings module split, not as a patch in the program repo.
- [ ] Instance log port shows every error as an empty log; return a result with the error so frontends can show "log not readable"; the action becomes one enum in fs-settings.
- [ ] Windows system bin looks for the settings binary in the current folder; starter part landed, ensure_service in the module is still open.
- [ ] Form source serves only the fs-settings keys; serve every owner including scaffold keys, scoped by owner; pack the forms and a chosen record into the catalog.
- [ ] Land the store, rows and history steps of the settings cut as one fs-settings minor, after the rpc and module are on fs-settings 0.5.
- [ ] Limits MAX_LINES_READ, RESTRICTED_PAGE_MAX and WEEK_START_CHOICES move from code into data.
- [ ] First write the settings program supports: theme and frontend; before the rest of the write stage.
- [ ] Owner kind library is missing in catalog/owner-kinds.toml (prefixes: fs, module, theme, program, frontend, motion, sound).
- [ ] ProgramRules gets the state "not known": program scope not changeable, stored values not skipped.
- [ ] Additive "program rules not known" state (affects editability only) before the client change.
- [ ] 2026-12-15 Test `kb19_ensure_without_program_file` must be host-independent: today it depends on `/usr/bin/fs-settings` existing on the machine; give it a fixture path.
- [ ] Card (16.12.): SettingsHub.manage() is documented for fs-settings only but open to every connection of the person; when V1 narrows it, the starter (fs-kernel-starter own_keys.rs, read only) must be a named second reader.
- [ ] (21.12.2026) Pointer: the catalog's "read automatically every N" schedule (`CatalogSchedule` in fs-module-catalog) must become a settings value of this module (owner = the catalog); the card is in fs-module-catalog CHECKLIST.md. Needs a non-kind owner key declared in the catalog package, a reader, and texts.
- [ ] (21.12.2026, user decision, after ST-4) Who approves a release is CHANGEABLE: a permit/settings profile of our tools that the user chooses, PRESELECTED "only a human approves releases". Until the profile exists the Claude settings line stays as the default; nobody removes it. Lives as a settings profile in this module (CUT-settings §1 rows 2, 12: floor = the permit profile, enforced by the door; nothing picks its own profile). Pointer in fs-tool-release CHECKLIST.md.
