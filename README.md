# FreeSynergy module setting

FreeSynergy module `setting`: keeps the settings and profiles of one person (or of one instance) in the database and serves
them under the contract `settings`. It is meant to be the only place that writes settings to disk.

**Status: 0.7.0, the first version of this repository (limits: see the CHANGELOG).** What is here: the crate `fs-setting`, moved from the program `fs-settings`: the ports
`SettingsStore` and `InstanceStore` of `fs-settings` over the typed rows of fs-objects `v5::setting`, the start sequence with the
emergency mode, repair, and the batch write. Since SM-2 also: the key
declarations (crate `fs-setting-service`). The service is there too (`fs-setting-service serve`). What is NOT here yet: the module commands beyond set and reset, the exchange formats. The program `fs-settings` still has its own copy of this code until it moves to this module.

**What does NOT belong here:** what a setting or a profile is and the rules about them (`fs-settings` in the kernel), the doors of the
contract beyond their wire (the crate `fs-settings-rpc` holds the wire only), the keys of other programs, drawing, forms and texts.

## Crates

- `fs-settings-rpc`: wire + client cache/watch of contract `settings`, no rule of its own. Moved here from `fs-kernel-rpc` (head `2fa2b10f`); versions up to 0.6.x were published from there.
- `fs-setting`: `DbSettingsStore` (the store ports over the database), where the database file lies, `repair`.
- `fs-setting-service`: the service: the contract `settings` and the form source on one socket and one seat, the owner from the module person (unknown owner: the service stays up and answers `not-set-up-yet` to every read and change until "me" exists, then follows the owner without a restart; shipped defaults apply meanwhile), `--instance-layer` for the instance's database, no door for a run, `maker()` (feature `maker`) for a program that links the module in. The key declarations come from the trait `Declared`, the registry `Declarations`, and `Packages`, which reads `catalog/settings.toml` of every installed owner, only from folders of the system (`fs-trusted-path`) and without following links. An owner gets only keys under its own prefix; the same key from two sources is refused; nothing declared means nothing can be set.

## Two things called `settings`

`contract_version` in `catalog/commands.json` is the version of the module contract `settings` (commands + forms); the hub wire is `settings.capnp`, draft 0.2, a separate line.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI (Claude Sonnet 5.5). The commits say so (`Co-Authored-By`).
Every change is checked by tests and by a second review before it lands on `main`.

Licence: MIT OR Apache-2.0.

## Auf Deutsch

FreeSynergy-Modul `setting`: hält die Einstellungen und Profile einer Person (oder einer Instanz) in der Datenbank und stellt sie
unter dem Vertrag `settings` bereit. Es soll die einzige Stelle sein, die Einstellungen auf die Platte schreibt.

**Stand: 0.7.0, die erste Fassung dieses Repos (Grenzen: siehe CHANGELOG).** Hier ist: das Crate `fs-setting`, aus dem Programm `fs-settings` herübergezogen:
die Ports `SettingsStore` und `InstanceStore` von `fs-settings` über den typisierten Zeilen von fs-objects `v5::setting`, die
Startfolge mit Notbetrieb, Reparatur und das gebündelte Schreiben. Seit SM-2 außerdem: die Schlüssel-Angaben (Crate
`fs-setting-service`: Trait `Declared`, Registry, installierte Programm-Pakete mit `catalog/settings.toml`, nur aus einem Ordner des Systems und ohne Links zu folgen). Ein Programm bekommt nur
Schlüssel unter `program.<name>.`; derselbe Schlüssel aus zwei Quellen wird abgelehnt. Der Dienst ist da (Vertrag und Formular-Quelle auf einem Sitz, Eigentümer vom module person, sonst wird jede Änderung mit Grund abgelehnt, `maker()` zum Einbinden). NOCH NICHT hier: weitere Befehle, die
Austauschformate. Das Programm `fs-settings` hat noch seine eigene Kopie dieses Codes, bis es auf dieses Modul wechselt.

Mit Hilfe von Claude (KI, Anthropic; Claude Sonnet 5.5) gebaut. Die Commits nennen das (`Co-Authored-By`). Jede Änderung wird durch Tests
und eine zweite Prüfung geprüft, bevor sie auf `main` landet. Lizenz MIT OR Apache-2.0.
