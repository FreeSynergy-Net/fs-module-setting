# Mutants of the crate fs-setting

Moved with the crate from the program `fs-settings` (`crates/fs-settings-server/tests/MUTANTS.md`). The old runner outside the tree still
points at the old crate. MC1-MC3 were NOT run again for this crate. MC9, MC10, MC12 and MC13 were applied by hand here, one at a time;
each turned its named test red.

| Mutant | Edit | Red test |
|---|---|---|
| MC1 | `db_store.rs`: the result of `Store::inspect` ignored | `db_start` kc4 folder, kc2 |
| MC2 | `db_store.rs`: a broken file is opened anyway | `db_start` kc4 folder |
| MC3 | `repair.rs`: `remove_file` instead of `rename` | `db_start` kc5 |
| MC9 | `db_instance.rs`: the time from the caller | `db_log` `the_log_time_is_the_stores_own` |
| MC10 | `db_instance.rs`: an unchanged value reports a change | `db_log` `an_unchanged_value_reports_no_change`, `store_suite` kc16 |
| MC12 | `clock.rs`: the OS user from `USER` | `os_user` |
| MC13 | `db_batch.rs`: the batch in two transactions | `db_log` `a_failing_second_operation_leaves_the_first_unapplied` |
