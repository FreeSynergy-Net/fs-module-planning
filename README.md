# FreeSynergy planning modules

FreeSynergy planning modules: dependencies (RFC 9253), critical path, hand order, checklists, progress states, claims and the to-do data module (JSCalendar Task, RFC 8984; VTODO, RFC 5545). Built with help from Claude (AI). Licensed under MIT OR Apache-2.0.

**This is a group of building blocks.** Planning means: what, in which order, by whom, done when. Tasks, workflows (runner, Gantt) and later schedules share these parts instead of each carrying its own copy.

## Status

Version 0.7.0 (BREAKING: the library no longer serves or asks the person service, the service starts through `serve_late`, see CHANGELOG). 0.6.0 (BREAKING: contract 0.6, `fs-rpc` 0.6, `fs-person-service` 0.5 and `fs-objects` 0.2 from the registry; the due dates are served as `bars-in-time`; `task.edit` writes who is in charge and the progress). 0.4.0 (BREAKING: `fs-rpc` 0.5 and `fs-person-service` 0.4 from the registry; the contract doors ask the rules; the catalog says the package version in `version` and the contract in `contract_version`; the crate `fs-rank` left, `fs-lib-rank` is used). 0.3.2 (the served `due` is the JSCalendar `LocalDateTime` that `task.edit` takes, the zone beside it in `timeZone`; no longer a UTC time with `Z`). 0.3.1 (a newer or older running person service is used and no longer stopped, through the client of fs-person-service 0.3.1). 0.3.0 (BREAKING in the client crate through fs-rpc 0.4 types in `ensure_service`; `task.create` on a board with a label gives the task that label; a repeated `task.edit` tells the feed once). Before that 0.2.0 (the step key with another request is `step-reused` 422, a true repetition answers with the first record; `fs-tasks-core` `Error` is `non_exhaustive`; fs-interfaces 0.5.2, fs-objects 0.1.1; before that 0.1.5: heartbeat through fs-rpc 0.3.1 `Serving::with_heartbeat()`; the heartbeat runs through fs-rpc on Windows too (test green on the Windows runner); a Windows package (MSI) is not built yet, it follows once the MSI build is proven; catalog: `column` of `task.create`/`card.move` has `source` = the columns of the chosen board; `task.create` parameter `column` is optional, empty = the first column of the board; `board` has `context: boards`; fs-interfaces 0.5.1). Since 0.1.0 all own dependencies come from the registry `freesynergy`.

The old island (`fs-tasks-local`, `fs-tasks-testdata`, `fs-tasks-server`, frozen `tasks_v1`, old git pins) was removed in 0.1.0; its history stays in the branch `archive/tasks-legacy-before-0-1-0` (list of sha256 of the moved files: `docs/insel-umzug-sha256.txt`). Today the repository holds the crates `fs-tasks-core`, `fs-tasks-sample`, `fs-modules-planning` and `fs-modules-planning-client`.


## Form source (tasks)

The service `fs-modules-planning` is the module `planning`: socket `planning.sock`, data in `modules/planning`, the one constant `fs_modules_planning_client::SOCKET_PROGRAM`. Next to `tasks.capnp` it serves `FormSource` (level 1) on the same socket: form `cards-in-columns@1.1` (`catalog/forms.json`; `@1.0` is still read as its subset: `order`, `create`, `remove` and the `writes` of `move` come with 1.1), the three write commands `card.move` (`board`, `column`, `index`), `task.create` (`title`, `board`, `column`, `index`) and `task.delete` through `invoke` with text values, named by their capability key of the contract (the host binds them as `planning.<key>`); unknown, doubled or missing arguments are refused with the reason; `may` says what the provider supports (the core has no rights per person). `column.create`, `claim`, `release` and `note` are not commands yet: no service serves them, so they are not in `catalog/commands.json`. The file `catalog/commands.json` names the commands by the same keys the service reports (`task.create`, `card.move`, `board.open` ...), without prefix. It runs the heartbeat of fs-rpc (Unix). The owner of the store is the person "me" of the module `person`: the program asks its service (`PersonServiceOwner`, started if it is not running) and does not start without it (`owner-no-me`, `owner-unreachable`); the catalog says `requires: person`. `catalog/commands.json` has two numbers: `version` is the version of the package (a test compares them; the host compares `at_least` of a neighbour with it), `contract_version` is the version of the command set and forms and rises only when they change.

**Editing a task:** the command `task.edit` (`record` = the uid; `title`, `description`, `due`, `priority`; at least one, an empty optional field removes it) is in the service and in `catalog/commands.json`; the service also serves `Items.edit` of the contract.

## Modules that will come (targets, not present)

Decision (strategy 6e, F2): the renaming to `fs-todo` stays a later step. A bundle `fs-planning` is made only when at least two programs use the parts (ADR 0101 E2); until then the parts below are single modules.

- `fs-dependency`: dependencies between items (RFC 9253 `FINISHTOSTART`, `DEPENDS-ON`), cycles, readiness.
- `fs-critical-path`: critical path and slack (CPM), built on `fs-dependency`.
- `fs-lib-rank`: hand order of items (fractional rank; its own repository `FreeSynergy-Net/fs-lib-rank`, from the registry, a thin adapter around `fracindex`; used by `Board.place` of `fs-tasks-core`).
- `fs-checklist`: checklists with their own order, built on `fs-lib-rank`.
- `fs-progress`: progress states as a rule set with RFC 8984 defaults.
- `fs-claim`: who takes an item, and until when.
- `fs-todo` (data module): the to-do item as JSCalendar Task (RFC 8984) / VTODO (RFC 5545), with `fs-todo-testdata`.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI. The commits say so (`Co-Authored-By`). Every change is checked by tests and by a second review before it lands on `main`.

## Gates

`cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings -W clippy::pedantic`, `cargo test --workspace --all-features --locked`, and the coding rules of fs-release (`scripts/gates.sh`). CI: `.github/workflows/check.yml` (fs-release v0.0.11) and `windows.yml` (`_windows-check.yml@v0.0.11`).

Licence: MIT OR Apache-2.0.

## Auf Deutsch

FreeSynergy-Planungsmodule: Abhaengigkeiten (RFC 9253), kritischer Pfad, Handreihenfolge, Checklisten, Fortschrittszustaende, Ansprueche und das Aufgaben-Datenmodul (JSCalendar Task, RFC 8984; VTODO, RFC 5545). Mit Hilfe von Claude (KI) gebaut. Lizenz MIT OR Apache-2.0. Stand: Die alte Insel (`fs-tasks-local`, `fs-tasks-testdata`, `fs-tasks-server`) ist in 0.1.0 entfernt; ihr Verlauf bleibt im Zweig `archive/tasks-legacy-before-0-1-0`. Version 0.4.0 (BRUCH: `fs-rpc` 0.5 und `fs-person-service` 0.4 aus der Registry; die Vertrags-Tueren fragen die Regeln; der Katalog nennt die Paketversion in `version` und den Vertrag in `contract_version`; das Crate `fs-rank` ist ausgezogen, `fs-lib-rank` wird genutzt). 0.3.2 (das ausgelieferte `due` ist die JSCalendar-`LocalDateTime`, die `task.edit` nimmt, die Zone daneben in `timeZone`; keine UTC-Zeit mit `Z` mehr). 0.3.1 (ein laufender person-Dienst neuerer oder aelterer Version wird genutzt und nicht mehr beendet, durch den Client aus fs-person-service 0.3.1). 0.3.0 (BRUCH im Client-Crate durch fs-rpc-0.4-Typen in `ensure_service`; `task.create` auf einem Board mit Label gibt der Aufgabe dieses Label; ein wiederholtes `task.edit` meldet dem Feed einmal). Davor 0.2.0 (derselbe Schrittschluessel mit anderem Auftrag ist `step-reused` 422, eine echte Wiederholung antwortet mit dem ersten record; `fs-tasks-core` `Error` ist `non_exhaustive`; fs-interfaces 0.5.2, fs-objects 0.1.1; davor 0.1.5: Herzschlag ueber fs-rpc 0.3.1 `Serving::with_heartbeat()`; der Herzschlag laeuft ueber fs-rpc auch unter Windows (Test gruen auf dem Windows-runner); ein Windows-Paket (MSI) wird noch nicht gebaut, es folgt, sobald der MSI-Bau nachgewiesen ist; Katalog: `column` von `task.create`/`card.move` hat `source` = die Spalten des gewählten Boards; `task.create` Parameter `column` ist optional, leer = erste Spalte des Boards; `board` mit `context: boards`; fs-interfaces 0.5.1). Die Umbenennung zu `fs-todo` bleibt ein spaeterer Schritt; ein Bausatz `fs-planning` entsteht erst, wenn mindestens zwei Programme die Teile nutzen (ADR 0101 E2).

**Aufgabe aendern:** der Befehl `task.edit` (`record` = die uid; `title`, `description`, `due`, `priority`; mindestens eines, ein leeres optionales Feld entfernt es) steht im Dienst und in `catalog/commands.json`; der Dienst bedient auch `Items.edit` des Vertrags.

**Waiting for "me":** the module person creates the person "me" at its first start. `fs-modules-planning` starts through the shell of every module service (`fs_kernel_service_shell::serve_late`) and never gives up: until "me" exists it stays up, answers every page empty with the notice `not-set-up-yet` and refuses every other call `not-set-up-yet` 503; when "me" comes, its own doors open without a restart (a connection made before is told to connect again). `--sample`, `--instance` and `--actor` are gone with the old start (the shell takes none of them; see the CHANGELOG).
