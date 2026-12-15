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
- [ ] ST-1: the 13 keys used in code but declared nowhere (fs.look.compact, fs.look.nothing, fs.look.zoom, fs.look.mode, fs.open.title, fs.open.recent, fs.open.language, fs.open.ask-again, fs.shell.style, fs.shell.scheme, fs.tasks.board, fs.tasks.exe, fs.mcp.secret) are only literals in test fixtures; none has a code consumer in any repo (checked 15.12.2026), so none is declared. Declare each in `catalog/settings.toml` (with a de/en text, default and an acceptance test: declared, default valid, wrong kind refused) in the same commit that adds its consumer.
- [ ] fs.look.theme (starter catalog) has no consumer; consumer needed; duplicate of fs.look.style, to be merged into one key.
- [ ] fs.look.color-scheme (starter catalog) has no consumer; consumer needed; duplicate of fs.look.scheme, to be merged into one key.
- [ ] fs.look.icon-set (starter catalog) has no consumer; consumer needed (icon lookup by freedesktop name), or the row is removed.
- [ ] fs.look.font (starter catalog) has no consumer; consumer needed, or the row is removed.
- [ ] fs.look.motion (starter catalog) has no consumer; consumer needed, or the row is removed.
- [ ] fs.look.sound (starter catalog) has no consumer (components-sound events.rs says "later"); consumer needed, or the row is removed.
