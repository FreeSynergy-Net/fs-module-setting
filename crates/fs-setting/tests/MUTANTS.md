# Mutants of the crate fs-setting

Moved with the crate from the program `fs-settings` (`crates/fs-settings-server/tests/MUTANTS.md`). Definitions and runner live OUTSIDE the
tree (`/srv/FreeSynergy/.scratch/mutanten/fs-settings/fs-settings-server/run-mutants.py`) and still point at the old crate; they were NOT
run again for this crate.

| Mutant | Edit | Red test |
|---|---|---|
| MC1 | `db_store.rs`: the result of `Store::inspect` ignored | `db_start` kc4 folder, kc2 |
| MC2 | `db_store.rs`: a broken file is opened anyway | `db_start` kc4 folder |
| MC3 | `repair.rs`: `remove_file` instead of `rename` | `db_start` kc5 |

Mutants of code that lives here whose red test has not arrived in this repository yet (it tests through the service or the exchange):

| Mutant | Edit | Red test in the old program |
|---|---|---|
| MC9 | `db_instance.rs`: the time from the caller | `instance_cmds` kc12 |
| MC10 | `db_instance.rs`: an unchanged value reports a change | `instance_cmds` kc12 |
| MC12 | `clock.rs`: the OS user from `USER` | `os_user` (both tests) |
| MC13 | `db_batch.rs`: the batch in two transactions | `exchange` kc10, kc9 |
