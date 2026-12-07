# Changelog

Version = tag.

## Unreleased

- First crate (workflow modul-neu, work package SM-1; written with AI help, Claude Sonnet 5.5): `fs-setting`, the settings database behind the store ports, moved from `fs-settings-server` of the program `fs-settings` (head `871c4d21`) without change of behaviour; the writes of a batch (`Op`, `Target`) moved with it. Dependencies are registry versions now (`fs-settings` 0.2, `fs-objects` 0.1, `fs-types` 0.1). Not moved: the one-time legacy import, so the test KC2 no longer imports old files.
- Auf Deutsch (mit KI-Hilfe geschrieben, Claude Sonnet 5.5): erstes Crate (Workflow modul-neu, Arbeitspaket SM-1): `fs-setting`, die Einstellungs-Datenbank hinter den Speicher-Ports, aus `fs-settings-server` des Programms `fs-settings` (Head `871c4d21`) ohne Änderung des Verhaltens herübergezogen; die Schreibschritte eines Bündels (`Op`, `Target`) sind mitgezogen. Abhängigkeiten sind jetzt Registry-Versionen (`fs-settings` 0.2, `fs-objects` 0.1, `fs-types` 0.1). Nicht mitgezogen: der einmalige Import der alten Dateien, deshalb importiert der Test KC2 keine alten Dateien mehr.
