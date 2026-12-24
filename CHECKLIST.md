# Open work – fs-module-planning

These are the open items for this repo.

- [ ] 24.12. Card (S1 order, C9, planning 0.17 family move; branch c9/family-0-9, local): ALL GREEN on the new family: clippy --workspace --all-targets --all-features -D warnings clean, `cargo test --workspace` 0 failures (93 result lines ok). Moved: pins (interfaces 0.9.0, types 0.2.6, module 0.9.0, rpc 0.17.0, shell 0.16.2, kit 0.16.0, objects 0.5.1, jscalendar 0.2.1, decision 0.8.8, components 0.16.1, person-directory kernel 0.9.0), renames, Reach-based launcher/connect, Caller of fs-kernel-way, `Start` holds a PrivateDataDir, `ModuleCatalog::parse`, shell `installation_source`, pointer crates kept (tool rule), catalog regenerated (catalog_version), help texts as text objects `planning.help.*`, doors.json with the catalog header. OPEN cards from this move: (1) the integration test tests/person_owner (drove the OLD person-service binary) is removed; restore it from git history of 5b663e1 on person 0.9.0 and its client (C2); (2) conformance v1 SKIPS (not failures, C3's reading of fs-kernel-module rules_type.rs:27 and rules_errors.rs:86): `T source type` (no form of planning names its type: give the forms a `type` as catalog does) and `9 board.*/lane.*` (the first form page has no row whose `may` holds these words: build rows' `may` per record or declare them Set with `set_may`); `HR*` (no human_only command) and `NA1-NA5` (narrowToAi not declared) stay skips by design; (3) the 3-head split for review (renames+pins / rpc+door wiring / catalog+texts).
- [ ] 23.12. Lane record moves to the board module: at LN-1 the board module (C2) adopts the Lane kind and planning deletes its copy in the SAME wave (never two homes); fields exactly as in ideas/CUT-lane-object-color-2026-12-23.md (stored: name, color, order key, limit; computed: before, after, count, over-limit); same ids carried over, no shim. Today the stored fields live on the column (`Column::color`, `Column::rank`, `Column::wip_limit`), the computed ones in `lane_rows.rs`.
- [ ] 23.12. Capability keys `lane.set-color`, `lane.clear-color`, `lane.add`, `lane.move`, `lane.set-measure`, `lane.clear-measure` and `lane.delete` (seven keys) are not on the capability list of fs-interfaces: add the lines there (stable), then cut the two entries of `PENDING` in tests/commands_known.rs and the client catalog test. The host drops a command it does not know, so the next release of planning waits for that list.
- [ ] 23.12. Lane sight: `count` and the refusal of a delete are computed through the handle of the reader, but there is no sight per person yet (only the owner reaches the socket), so no row can show two readers with different counts. When rights per person exist: a row with two readers of different sight; a refusal that names only the count the reader sees, and says "the lane is not empty" without a number when hidden cards also block it.
- [ ] 23.12. N1 (rides with the per-person sight card above): the lane delete refusal names "{n} card(s)"; when hidden cards also block it, it must say "the lane is not empty" with no number. Card only, no code yet.
- [ ] 23.12. Param kind `color`: the sheet reader (fs-interfaces `Art`, `commands.json` param types) knows only records, text, flag, command, time, reference, number; `color` is read as `Other("color")`. Add the kind there, then give `color` of `lane.set-color` the type `color` so the form draws the picker (today it is `text`; the module parses and refuses a bad hex either way).
- [x] 23.12. Lane delete as the standard word `delete` (no `move_to`): today a lane leaves through the column edit (`column.create`) and is refused while it holds cards (message names the count only). A delete of a by-field / by-condition lane needs the visible "no lane" place for cards that matched only that lane (a computed row of the lanes read); there are no such lanes in planning yet, so it comes with the membership kinds. (done 23.12. as the own command `lane.delete` with the optional `move_to`, as the later order of the strategy says; `tests/lane_delete.rs`; the by-field / by-condition "no lane" place stays open with the membership kinds)
- [ ] 23.12. Trash and restore of lanes: planning has no `records.trash` semantics for columns, so none was built. Rule to build with it: a lane in the trash keeps its order key; on restore it returns to that key if free, else next to its old neighbour; a card pointing at a trashed lane is refused for writes until restore or purge; a purge with references pointing at it is refused naming only the references the reader can see; steps pointing at a lane on delete are refused under the same sight rule.
- [ ] 23.12. Lane slice 2, part C: the rollup counts only the estimate (`estimatedDuration`) times a dimensionless multiplier; a rate multiplier (`iso4217:EUR/h`), the task cost fields (LN-5), the assignment share and the actor multiplier (LN-6) and the effective-cost calculator (LN-7) are not built. The colour picker and the board channel `color` are C14's.
- [ ] 23.12. Form version of the lane fields: they were added to `rows@1.1.0` (the highest `rows` of the fs-interfaces 0.7.2 list; `rows@1.2.0` is not on that list and the kit refuses it). When the pins move to fs-interfaces 0.8.x (`rows@1.2.0` there = pinned rows, additive), serve and declare `rows@1.2.0` and move the Lane fields (`color`, `before`, `after`, `limit`, `count`, `over-limit`, `note`, `multiplier`, `value`, `time`, `rollup`) with it, in every copy (`catalog/forms.json`, `data/forms.json`, `commands.toml` sources).
- [ ] 23.12. Generic settings command for the lane cost fields: `lane.set-measure` / `lane.clear-measure` are the interim; they go when the settings profile of a lane (`settings.set`) exists.
- [ ] No planning form declares the type it shows: the kit row "T source type: no declared form names its type" is a named skip in `ALLOWED_SKIPS` (tests/conformance.rs, tests/guarded_core/main.rs); declare the type in the forms, then remove the skip.
- [ ] Outcomes (TV-2) are in `fs-tasks-core` but no command ends a task through `Task::end` yet and no form shows the facts (why, where); the stored truth is the vendor member `freesynergy.net:outcome`; export mappings (JSCalendar, iCalendar) for `skipped` are not written yet; `who` should become the acting profile once PT-5 exists.
- [x] (2026-12-15) Outcome facts are typed: `Reason` and `Station` (blank = no value, parsed once) instead of bare strings in `OutcomeFacts` (advisor review N1, TV-2). Open: `Reason` as a full RFC 7807 problem (type, title, detail) when a command takes it.
- [ ] N1 (3d, before the first release that carries outcomes): `Reason::parse` and `Station::parse` are public and unbounded; make `FactLimits::facts` the only public way once the first command takes facts.
- [x] (2026-12-15) N2 and N3 of the bound (3d): `OutcomeProblem` is `#[non_exhaustive]`; `max_chars = 0` is refused at load.
- [x] (2026-12-15) Length bound for `Reason` and `Station` as data at the edge (3d N1, TV-2): `[facts] max_chars` in `data/outcomes.toml`, `TaskOutcomes::fact_limits().facts(reason, place)`; a command that takes the facts must go through it.
- [ ] Plan: the task ids in `TaskPlan` (`unplaced`, `doubts`) are bare strings (old module stock); give them a typed task reference when the task type moves to it (advisor nit, G2).
- [ ] 15.12. `tests/person_owner` must start the person service of the LOCK, never one installed on the machine (`modules/person/service` is looked for before the binary next to the program, so on a machine with an older package the test ran the old service and was green where CI was red). Needs a way to tell the person client where its program is (card at fs-person-service client: an explicit program path or a no-system-folder switch), then the test uses it.
- [ ] Gantt renderer (G3, 3d): if the contract allows values on `gantt.doubt`, also carry the placed start and end.
- [ ] Gantt renderer (G8, C4's G4/G5 first): `TimelineSource` from this tree in fs-components-timeline.
- [ ] 21.12. Access tags as typed objects in the door · a typed access tag owned by a group, enforced once in the door, default deny; public export refused visibly; a security module needing a full review
- [ ] 21.12. Assignee is any actor, not only a person · the assignee becomes a profile reference of any actor kind; the door decides who may assign whom; an AI assignee is always marked
- [ ] 21.12. Board create fails with 400 on planning default board · Creating a board returns 400: the planning default board works only with exactly one board, and the kanban component sends the lane of the column; rule for now: one board means that one, else 400 with a reason; the form may need a field for the lane per column.
- [ ] 21.12. Catalog-contract commit (a7a81333) must not land alone; rebase needed after lib-rank 2288714d · open
- [ ] 21.12. Changed due date sent as UTC instant · A changed Due keeps the UTC instant, but the edit command wants a local date-time, so the edit is refused or shows UTC instead of local time; planning must accept or convert the instant
- [ ] 21.12. Command-note code duplicated in planning and board; move it to fs-objects (needs a command field there) · open
- [ ] 21.12. Computed schedule shown as a calendar scope · The critical path from plan::schedule shown as bars-in-time scope "schedule"
- [ ] 21.12. Consumer adaptation for the calendar library version 0.1 in the planning module: match arms on RelativeTo and AlertAction need real cases instead of a catch-all; error conversion; alert literals to the constructor; participant fields in the facts file · Needed before the 0.1 switch of the shared calendar library.
- [ ] 21.12. Copied service helpers between board and planning (cleanup) · argument, core-conversion, facts, board model, repo backend, rank and CSS-name copies remain; planned removal in the shared kit
- [ ] 21.12. Day-off warning reads only official holidays · planning warns about a day off only for public holidays of the place, never for celebrated days
- [ ] 21.12. Due-date form rejected on review (B-M1): routing must go through the FormTable kit; fix and new head needed · bug · open
- [ ] 21.12. Edge kinds use standard relation words · Finish-to-start and similar edge kinds use the words of the RFC 9253 relation types or the calendar relation words, not own abbreviations
- [ ] 21.12. Enum match candidates to objects · 8 kind-A, 1 kind-B, 1 kind-C, 8 duplicate blocks shared with board and tasks; dependency edge kinds, readiness states
- [ ] 21.12. Export reads as its audience · an export reads through the door as the audience (everyone or a group), never as the owner
- [ ] 21.12. Fact limits: facts as the only public way · the limits object must make its facts function the only public way and its character limit private, card in the planning checklist
- [ ] 21.12. First module MSI on Windows · the planning module builds an MSI with Windows target set, then the other modules follow
- [ ] 21.12. Flaky planning test with two-second heartbeat limit · The planning test for the person owner has a hard two-second heartbeat limit and builds the binary during the run; raise the limit or build first; observed once in CI on 25.11., watch it
- [ ] 21.12. Gantt doubt carries placed start and end · If the contract allows values on the gantt doubt, carry the placed start and end too
- [ ] 21.12. Git dev pin for texts pack · The planning crate depends on fs-texts-pack through a git dev pin (d4eb70c6) to replace at the next pin round
- [ ] 21.12. Heartbeat of planning version 0.0.3 comes from commands.json line 3 · Heartbeat version wrong
- [ ] 21.12. Import, export and query of tasks in the catalog · task.import and task.export (VTODO) and task.query; core already present
- [ ] 21.12. Items.edit bypasses the planning rules · Planning edit skips the permission rules the create and delete calls use, so a bot under the same OS user can write; must be fixed before version 1
- [ ] 21.12. KASKADE-05-K2: dead PENDING array in test every_command_key_is_on_the_capability_list · Simplify to "every key is known" next time the file is touched; CHANGELOG 0.1.2 names Param under fs-interfaces instead of fs-module.
- [ ] 21.12. KASKADE-05-K4: args.rs doc for take_neighbour and Cargo.toml comment · Doc says neighbour card, but it now reads board and column too; remove the old "v0.1.3 has fs-interfaces v0.1.0" comment.
- [ ] 21.12. Lane key as reference to person · The lane key of the planning module is declared as a reference to person (card RN-3b)
- [ ] 21.12. Lane membership kinds and exact decimal work factor · Membership by field and by condition (reusing ConditionSpec), and the work factor as an exact decimal, never a float
- [ ] 21.12. Lane objects LN-2 to LN-4 · lane settings profile (colour, working factor, default), lane reference step, time bars read the factor; the board side gets add-lane and lane settings
- [ ] 21.12. Live watch for planning rows · Planning cannot be observed through rows@1.0.0 (the host reports watch unavailable); lane and lanes:assignee are not live; boards without a label contain every card and the watch does not split scope (service side); solve in the next planning wave with stage 4 steps B1 and B4
- [ ] 21.12. M13: execution fields exception belongs to planning exec.rs · Document it in fs-tasks-core/src/model/exec.rs.
- [ ] 21.12. M9: sample data from fs-tasks-app as planning test data, marked as sample data · First check what -testdata already covers.
- [ ] 21.12. Newest event and calendars releases not checked against person 0.3.1 · The publish run took along the newest event and calendars releases; their fit with person 0.3.1 is not checked
- [ ] 21.12. No command writes the task assignee; add it through task.edit with an assignee parameter (card F5) · open
- [ ] 21.12. Old dependencies on the old organisation · The planning module still depends on old-organisation sources at tags and revisions, including a person revision
- [ ] 21.12. One Gantt row per task · Each task gets one Gantt row with its bar, milestone or doubt as its one child, so unplaced tasks keep their row
- [ ] 21.12. Other person passes every contract door · planning has no rights per person; not invented in this change (decision needed)
- [ ] 21.12. Other system-given default names as text references · The default board of planning, group defaults and similar system names should become text references, one change per module when touched
- [ ] 21.12. Outcomes end tasks and show facts · No command ends a task with the outcome yet and no form shows the facts (why, where); export mappings for skipped tasks are not written; the acting person should come from the profile once it exists
- [ ] 21.12. Outline through the parent relation · Outline by relation parent, WBS derived, task.create with parent; after B4
- [ ] 21.12. PARAM-SOURCE P2 and P5: lanes:column axis and source on task.create and card.move · Columns live only in layout.columns, no source returns them; then source on column for task.create and card.move.
- [ ] 21.12. PARAM-SOURCE-K2: lanes.rs resolves the board twice, dead arm · column branch before chosen; header of lanes_column.rs says Projection, should say Contract test; order test only with default columns.
- [ ] 21.12. Pin in the planning module to an old people commit must be cut before the rename · Test data is excluded, so nothing breaks today.
- [ ] 21.12. PLAN-COLUMN part 1: task.create column optional, default first column · Column becomes optional on task.create (first column of the chosen board, default todo); card.move stays required (planning 0.1.3).
- [ ] 21.12. PLAN-K2: stale texts in planning 0.1.0 · CHANGELOG first paragraph "Lock aus git", README version lines (DE line 44, EN line 16), semver.yml comment "both packages" (there are five).
- [ ] 21.12. PLAN-K3: unclear whether a host with fs-interfaces 0.4.0 or 0.4.1 accepts the catalog with pending keys · Pending board.rename and board.delete keys; check before a host uses it; stable only with the capnp method Boards.rename/delete. (decision needed)
- [ ] 21.12. PLAN-K4: default board_delete in fs-tasks-core reports "board.create" · interface/boards.rs:74 default message is wrong.
- [ ] 21.12. PLAN-R2: check-sources flags 7 old findings in excluded crates · Decision needed: delete the crates (replaced by fs-modules-planning) or lift to the registry; the source gate is not loosened, red until then. (decision needed)
- [ ] 21.12. PLAN-R4: commands.json exists twice (repo root and client data folder) · Wanted: one source, once a published crate can read it.
- [ ] 21.12. PLAN-R5: conformance rules of the removed fs-tasks-testdata not covered · Checklist, trash and purge, subtasks, alerts, leak, series and read-only rights are not covered; add as module tests where needed.
- [ ] 21.12. Planning 0.3.0 has no package; schema upgrade untested with real data · no real run with an old data file or with a running old service
- [ ] 21.12. Planning 0.3.1 release: drop the temporary git-patch commit, update person service to 0.3.1 from registry, land, tag · branch prepared (planning-0-3-1-r2) but unreleased (started)
- [ ] 21.12. Planning and person version pairing · the pairing planning and person can only be a minimum version; the tasks package cannot pin an exact pair; release notes state it honestly
- [ ] 21.12. Planning and task-core crates on 0.7.0 are still built on the 0.6 contract · they need a release on the 0.7 interfaces before the starter can use them
- [ ] 21.12. Planning apply checks order wrong · apply checks expect and step before known (core.rs:158-163), so an unknown command with a broken expect gives 400 instead of 404; cosmetic
- [ ] 21.12. Planning B3 scope resolved on subscribe · Resolve the scope to an ID when subscribing; unknown gives 404; the name comparison in ScopeMemo loses silently after a rename (with B2b)
- [ ] 21.12. Planning B4 update pump is too slow · The pump costs boards times reads per change (scope.rs:50-57); determine board membership once per change; later
- [ ] 21.12. Planning brute-force fix: 400-run log missing · At the next tag REV_RUNS=400 must be run; the log of 400 runs with durations is missing
- [ ] 21.12. Planning brute-force fix: CHANGELOG time is local only · "under 8 s" holds locally; CI takes 19 to 24 s
- [ ] 21.12. Planning brute-force fix: cycles over ghost nodes not guaranteed · The header says every kind of graph, but cycles through ghost nodes are not guaranteed
- [ ] 21.12. Planning brute-force fix: REV_RUNS below 8 fails · With REV_RUNS under 8 the asserts fail
- [ ] 21.12. Planning card leaves a board through edit · A card leaves its board when edited (from task.edit); changes(scope) costs heads times tasks
- [ ] 21.12. Planning CHANGELOG cleanup · The planning changelog holds 85 German lines to clean up
- [ ] 21.12. Planning CHANGELOG line about 07bf0946 · The line "not on main yet" must be corrected before the tag
- [ ] 21.12. Planning CHANGELOG names fs-person-service as dev-dependency · planning and event CHANGELOG entries name fs-person-service as dev-dependency (it sits under dependencies); one sentence of the R2 line is outdated
- [ ] 21.12. Planning CHANGELOG pin line under the wrong version · The pin line is under 0.0.5 but not in tag v0.0.5; move it to 0.0.6 at the next version step; comment "v0.1.3 has fs-interfaces v0.1.0" in crates/fs-modules-planning/Cargo.toml is outdated
- [ ] 21.12. Planning CHANGELOG windows-sys contradiction · Entry for fs-tasks-sample says 0.61.2 to 0.52.0, later back to 0.61.2; name fs-lib-jscontact in the new entry
- [ ] 21.12. Planning checklist open items · command and forms, export mappings, the owner profile, typed reason and station, cards for no-contract tasks
- [ ] 21.12. Planning client cannot find the packaged person service · the client looks next to itself or in usr/bin, but the package installs it under libexec; if person is not running, planning cannot start it
- [ ] 21.12. Planning command keys and built-in lists grow by string chains · any new command or list needs edits in several files; drift risk
- [ ] 21.12. Planning contract doors: CI red until pins exist; local patch and uncommitted lock · raise minimum versions to released versions at landing
- [ ] 21.12. Planning contract version 0.1.4 round · Planning carries the single word list in Progress and a contract version 0.1.4
- [ ] 21.12. Planning dialog shows raw field names (labels from the parameter) and the delete question does not name the card · Real remaining gap after the proof was corrected; the contract fields must carry the card title.
- [ ] 21.12. Planning forms declare their type · No planning form declares the type it shows; a named skip in the conformance allow-list stays until the forms declare it
- [ ] 21.12. Planning has no deny.toml · The licence gate is missing for planning
- [ ] 21.12. Planning is not owner-only and lacks a second lock · planning checks capabilities and the board delete right only, with no "not a person" second lock; left open for the run-seat rules
- [ ] 21.12. Planning kinds Baseline, Risk and Collection · Baseline as a memento, Risk, and Collection (portfolio); after K3
- [ ] 21.12. Planning loader runs cost kind kit · The planning loader must call the cost kind kit run; kit runs are not done by anyone yet
- [ ] 21.12. Planning module builds from a start value with the owner ready · the owner lookup with retry moves to the service binary, planning needs no link to person in stage 1
- [ ] 21.12. Planning module carries old parameter words · Planning 0.3.1 has parameter words number and time in its command file, which the new host must refuse as too old, not half-read (condition of the first-version step)
- [ ] 21.12. Planning picture-review fixes S1 and S2 · A damaged task (zone, due, start or estimated duration broken) fails the whole page; omit the due date per card; UTC outside years 0000 to 9999 is not RFC 3339 (not caught for due_instant)
- [ ] 21.12. Planning picture-review fixes S3 and S4 · Contract comment: time at facts in RFC 3339, progress scale 0 to 100; forms.json field progress (text) and channel progress-to-percent are confusing, rename or comment
- [ ] 21.12. Planning picture-review fixes S5 and pre-V1 test · CHANGELOG (German) says board is optional in commands.json; before V1 test the time-change gap and the double hour
- [ ] 21.12. Planning release plan without a fake owner · The release plan still uses a fake owner (binary does not start until S3-7b); needs PersonServiceOwner
- [ ] 21.12. Planning release with bars-in-time for due tasks · raise the contract version (now 0.1.2) so a version requirement can tell the release apart
- [ ] 21.12. Planning rule: group "Evening" in day.toml
- [ ] 21.12. Planning rules do not refuse column create and column limit · these commands are missing from the known list; no effect today because the provider supports both
- [ ] 21.12. Planning service does not start in a container (host-notice-data-no-socket)
- [ ] 21.12. Planning small docs and drop items from fix beat race
- [ ] 21.12. Planning store open reports busy · Opening the store reports busy so that a hung store does not count as alive (fix beat race K-A, commit 4a84a8d7)
- [ ] 21.12. Planning test file split exists only locally · the split commit is not pushed; the pushed single file has 328 lines and breaks the length rule
- [ ] 21.12. Planning test name "serves" checks no real call
- [ ] 21.12. Progress per project
- [ ] 21.12. Project calculators: work breakdown numbering, critical path, buffers, earned value, budget status, overload · Calculators are small libraries over module data, store nothing
- [ ] 21.12. Project file formats: task list format and CSV; read-only for the Microsoft Project XML
- [ ] 21.12. Rank library moves to its own repo · the rank crate is in two repos (planning and board) and both move to the rank library repo, no rename
- [ ] 21.12. Read commands missing in planning and person · planning and person offer no get, list or search commands, so AI and scripts cannot read tasks
- [ ] 21.12. Read doors not screened per record; no rules test for reads · reads are always allowed; per-person rights need the screening step
- [ ] 21.12. Readiness asks the outcome, not a fixed word list · "finished" and "frees the next task" come from the outcome entry; blocked stays derived, never stored
- [ ] 21.12. Real rights per person for the "may" list: today only the owner is allowed through the socket, and "may" lists provider capabilities; comes with multi-user, groups and Kanidm
- [ ] 21.12. Reason as a full problem object · Reason as a full RFC 7807 problem (type, title, detail) when a command takes it
- [ ] 21.12. Recurrence rule column is empty · the recurrenceRule column waits for the JSCalendar conversion, which is missing
- [ ] 21.12. Relation commands in the catalog · relation.create and relation.delete per RFC 9253 plus the gap; after B4
- [ ] 21.12. Reminder check point · Not checked yet
- [ ] 21.12. Rename fs-modules-planning to fs-module-planning · Module rename with its client and sample crates
- [ ] 21.12. Rename task edit to task update · the base function word is update (three of four record modules use it)
- [ ] 21.12. Repin of planning test data to fs-tasks testdata after the person directory move (P-2)
- [ ] 21.12. Research: working time, baseline and cost · Working time (RFC 7953), baseline, cost (MSPDI, ISO 4217, earned value); check the cpm-planner-core crate
- [ ] 21.12. Review b2 items: SOLL 4 (page loads all cards before skip and limit) is fixed for the layout but still reads all tasks; SOLL 6 (description without content type) open (started)
- [ ] 21.12. Review planning-no-anchor follow-ups · Five items: test that undo and revert are refused in sample mode (a mutant survives); owner tests use a short deadline (each takes about 30 seconds); owner-unreachable message says has no me yet instead of person service not reachable; README paragraph for --sample only in English; process test of --sample over the socket
- [ ] 21.12. Sample data for planning via --sample · A documented --sample command for planning, like the person service has, with no seed file
- [ ] 21.12. Seller is a group profile · a shop is a group; proposals are attributed to its group profile; waits for the profile reference step
- [ ] 21.12. Silent database schema upgrade with no question and no backup · planning 0.3.x and the object library migrate the database file on first write; older versions refuse the file; the downgrade is possible only with a copy made beforehand; a guard step (ask, copy first) is designed but not built (decision needed)
- [ ] 21.12. Skipped frees the next task, failed and cancelled do not · decision: the flags are data per outcome, so the person can change them later without code (decision needed)
- [ ] 21.12. Sprints · Not verified; Jira help page gave 404
- [ ] 21.12. STEP-KONFLIKT-K3: task.edit reports a repeat twice · Part done 03.12 (planning 0.3.0, test step_reuse.rs:134). Open: old lines without fingerprint stay silent repeats, task.delete repeat gives 404, task.edit with expect gives 409, two STEP_REUSED constants with different meanings. (started)
- [ ] 21.12. SW-6 review MUST items: place() pins every card, so progress and label stop following (fix in fs-tasks-core, prefix of the target column only); forms.json 1.1 and order, create and remove are missing (SW-8 blocked); task.create leaves a task without uid after a placement error (double create)
- [ ] 21.12. task.create: "board" is optional (single board); otherwise planning refuses the create gesture from the component (fs-components v0.0.35 sends no lane); strict test "required parameter means ! channel" from forms.txt (REVIEW-sw6-r1 SOLL 1, before SW-8)
- [ ] 21.12. task.edit lacks the time zone · the planning command for editing a task does not know timeZone
- [ ] 21.12. TaskFilter.linkedTo for questions about a decision · Adds a filter so tasks can show which decision they implement
- [ ] 21.12. Tests for the tasks cut · ten cases: completion percents, refusal without reason or place, readiness after skipped and failed, export mapping, Markdown round trip, hand-edit proposal, git commit grouping, untagged task not exported, new outcome without code, readiness never stores blocked
- [ ] 21.12. Two completion percents · complete percent and ended percent over all steps, computed and never stored
- [ ] 21.12. Typed task references in plans · The task ids in the plan (unplaced, doubts) are bare strings; give them a typed task reference when the task type moves
- [ ] 21.12. Version bump with the next planning release · The removal of the rank member needs no version bump now; the semver workflow step is removed and comes back with the next planning release
- [ ] 21.12. Versions shown by check-system differ from installed packages · The check-system output shows person 0.0.3 and planning 0.1.1 while the installed packages are 0.3.1 and 0.3.2; not yet checked whether intended
- [ ] 21.12. Views for soon, anytime and someday · Add the date scope rule for the three views (soon, anytime, someday) to the planning form source; the agenda view of the calendar exists already.
- [ ] 21.12. Weather conditions on tasks and events · The task or event carries a condition spec as an extension property; planning evaluates it; a weather test answers yes, no or open (open when a place, time or forecast is missing)
- [ ] 21.12. Windows: the planning service binds only the Unix socket and the heartbeat is a null object on Windows, so no calendar window without a real heartbeat · Windows support for the planning service.
- [ ] 21.12. Idea: distribute tasks to foreign AIs and merge issues from several sources (planning plus import adapters); foreign tools by MCP behind our own interface with a description of abilities · Later (user, 29.11)
- [x] 23.12. Rollup: parent and subtask estimates · the rollup adds the estimate of a parent and of its subtasks; it double counts when the parent's estimate already includes them; the rule is stated in the lane doc (`lane_cost.rs`) and in the CHANGELOG intent (NOTE-lane-slice1.md); no code change (done 23.12.; counting leaves only stays undecided and is not needed)
- [x] 23.12. lane.set-measure: refuse a multiplier unit that is neither ucum:1 nor iso4217 (N2) (done 23.12., row `each_sign_and_unit_rule_refuses_alone_...`)
- [ ] 23.12. Lane delete race row (Advisor1 N1): a card moved into the lane between the layout read and the write is refused (board_edit re-reads under the writes lock), nothing written; also N2: a `move_card` failure inside lane.delete maps to UnknownTarget: give it its own refusal if it can occur; both move with the Lane to the board module (LN-1), no new planning code
- [ ] 23.12. K1 (Advisor2): once cards carry their own sight, the lane count covers only the cards the asker sees, and a lane of only hidden cards must not give its number away (count-only refusal of lane.delete included); with the per-person sight cards M1/M2
- [ ] 23.12. PIPE replaces the Lane object (user decision Q87): the lane code of slices 1-3 (landed 5b663e13: stored colour, rank key, limit, cost fields, rollup, lane.add/move/delete) is the old shape; the board column becomes a PIPE (one storage object, mode fifo|filo|bag, computed `next`, limit, status, kind filter) and the swimlane a view layout over pipes; no new lane code here; the cut and the conversion are tracked in the fs-tasks CHECKLIST (card "PIPE instead of a lane object") and at the board module

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Chain forms/scaffold (V0, 1)
- [ ] K2: Finish B4 Host-Provider-Port (fs-forms) with the fs-forms lift; B2a and B2b are already done.
- [ ] K2: Merge the b4 and k3c branches, then do the fs-starter lift (D1); the chain lift onto tags is done.
- [ ] Build the tasks FormSource in fs-modules-planning (K2) against fs-interfaces v0.0.31, after the research inventory and the tag chain.
- [ ] M2: Add planning commands `task.import` and `task.export` (text/calendar) on the existing `repo/transfer.rs`, with help texts in de and en, replacing the old transfer module.
- [ ] M3: Add planning commands `task.list`, `task.claim`, `task.release`, `task.next`, `task.status` and `task.note` on `repo/claim.rs`, with a separate error code for conflicts and without `--cost`.
- [ ] Add `board.rename` and `board.delete` to the planning capability list and the `tasks.capnp` contract for fs-interfaces 0.4.1, then trim the pending list in `commands_known.rs`.
- [ ] KASKADE-05: Simplify the dead PENDING loop in test every_command_key_is_on_the_capability_list, and correct the CHANGELOG 0.1.2 note that names fs-module instead of fs-interfaces.
- [ ] Fix task.edit so a repeated call is not reported twice, add the missing tests (revert, no feed event on repeat, second actor), and release 0.2.1.
- [ ] KASKADE-05: Decide: whether the catalog `version` field gets wider ranges or a split host, before releasing planning and event, since real versions break fs-tasks and fs-calendars.
- [ ] Implement the Param source `lanes:column:<board>` across fs-module, planning and fs-components (PARAM-SOURCE, plan column b).
- [ ] KASKADE-05: Make the take_neighbour doc in args.rs general (it now reads board and column too) and remove the old "v0.1.3 has fs-interfaces v0.1.0" comment from planning Cargo.toml.
- [ ] Fix lanes.rs to resolve the board once in the column branch, remove the dead Axis::Column arm, and correct the lanes_column.rs header to "Contract test".
- [ ] Fix the revert rule in planning rules.rs:45 so a non-owner cannot undo the owner's board.create and remove the board, before V1.
- [ ] Update stale texts in planning 0.1.0: the CHANGELOG "Lock aus git" paragraph, the README version lines (DE and EN), and the semver.yml comment saying "both packages".
- [ ] Decide: whether a host running fs-interfaces 0.4.0 or 0.4.1 accepts the planning catalog with the pending board.rename/board.delete keys, before wiring planning into a host.
- [ ] Fix the default board_delete in fs-tasks-core (interface/boards.rs:74), which still reports "board.create".
- [ ] Cover the conformance rules of the removed fs-tasks-testdata (checklist, trash/purge, subtasks, alerts, leak, series, readonly rights) in fs-tasks-core and planning.
- [ ] Keep one source for catalog/commands.json instead of two copies (repo root and the planning-client data folder), once a way a published crate can read it is found.
- [ ] M9: Add sample data from the fs-tasks-app sample folder as planning test data, shown as sample data, after checking what -testdata already covers.
- [ ] M12: Build the secret guard (off, warn, block; default block) as a kind-2 module with a component, after checking crates.io (noseyparker, ripsecrets) and the gitleaks licence; not before V1.
- [ ] M13: Document the "execution fields" exception (conversation 2026-11-18) in planning fs-tasks-core/src/model/exec.rs, citing the source file.

### Checks before V1 (8b)
- [ ] Before B4: resolve scopes to an ID on subscribe (unknown gives 404), signal lost or lagged feeds, and document LocalSet panics in the docs.
- [ ] Ship stage 4 before B4 in order: fs-interfaces V1a/V1b (resolve_scope, ChangeRef.scopes, FeedLoss), fs-rpc V2, person pin V3, then planning B4a and B4b.
- [ ] Fix planning B4 SOLL S6: the pump is O(boards × stored reads) per change in scope.rs:50-57; determine board membership once per change, later.
- [ ] Fix planning B4 SOLL S9 (cosmetic): apply checks expect/step before known in core.rs:158-163, so an unknown command with a bad expect returns 400 not 404.
- [ ] Close brute-force review items: log a 400-run release test, state the ghost-node cycle guarantee, correct the 'under 8 s' CHANGELOG claim, and fix asserts at REV_RUNS below 8.
- [ ] Implement the calendar event module per decision §10: planning serves `bars-in-time` for tasks as a second calendar source (first version items 1 and 2).
- [ ] Add `relation.create` and `relation.delete` to the planning catalog (RFC 9253 plus gap) after B4.
- [ ] Add outline support in planning: a hierarchy via relation `parent`, WBS derived, and `task.create` with parent, after B4.
- [ ] Expose the computed schedule (critical path from `plan::schedule`) as the bars-in-time scope `schedule` in planning.
- [ ] Research working time (RFC 7953), baseline and cost (MSPDI, ISO 4217, EVM; check cpm-planner-core).
- [ ] Decide: confirm the PM cut draft (SCHNITT.md, 30.11.) and answer the user questions F-A (own PM program?), F-B (write MSPDI?) and F-C (visibility of logged time).
- [ ] Add planning kinds Baseline (memento), Risk and Collection (portfolio) for PM cut §4.3, §4.1 and §4.5, after K3.
- [ ] Fix the planning CHANGELOG: the windows-sys contradiction in the fs-tasks-sample entry (0.61.2 vs 0.52.0), and name fs-lib-jscontact in the new entry.
- [ ] Fix planning stage-1 review items S1–S4: drop due for broken task cards, handle UTC outside years 0000–9999, correct WP1c comments, align forms.json progress.
- [ ] Harden the planning Gantt timeline before V1: fix the today-line crossing labels, label gap, cut-off month header, and text measuring.
- [ ] Stop planning cards leaving the board on edit, make changes(scope) cheaper, drop the fake-owner release plan, and move the CSS3 colour-name list into fs-jscalendar as one source.
- [ ] S3-6b: Add the error-path test for ChangeWatch::read_if_grew and wake the real window (rebuild_source) in image 2; share one Blinc flag across a process's windows.
- [ ] S3-7b: Give serve_with a deadline, complete the requires catalog entry per ADR 0104 open item 7, and make the parser reject unknown keys.
- [ ] Deliver lanes as a channel in planning (lane per status or owner), then add the attribute list and the cards-in-columns 1.4.0 contract or module update.
- [ ] Apply cards 19–21 to planning and fs-interfaces: lanes, timeZone as a cards-in-columns channel (Minor 1.4.0), and seed priority and estimate in planning.
- [ ] Ship the cards-in-columns@1.4.0 bundle P1–P7: interfaces catalog and test, ValueKind, assignees and lanes, planning channels, lane rows and classic rows.
- [ ] Move the duplicated person_owner.rs into fs-modules-person as PersonServiceOwner::standard_or_unreachable, then re-pin both programs.
- [ ] Fix the flaky planning test the_program_starts_and_serves_when_me_exists: raise the hard 2-second heartbeat limit or build the binary first, and find the root cause.
- [ ] Correct the CHANGELOG entries of fs-modules-person and fs-modules-planning that name an fs-components commit not in the graph, and move a misplaced language line in fs-settings.

### Components (4)
- [ ] Plan the full planning frontend after Calligra Plan from five unchecked drafts (P-F1 to P-F5); first closes the planning gaps (start, bars-in-time, dependencies, resources).
- [ ] Add a module rule for the date-range scopes Demnaechst, Jederzeit and Irgendwann in FormSource.page, as in the tasks model; the Demnaechst agenda view exists.

### Converting every program (blueprint and forms, no own code)
- [ ] Decide: start planning without a 'me' anchor or set it at install, so an empty database still starts and create, edit and delete work.

### Inventory: objects instead of if (02.12.)
- [ ] Teach task.edit the timeZone field (item 11c).
- [ ] Fix the one-process build log and column-title issues on the card, including settings not linked and planning rows reported unavailable.
- [ ] Push and land LS-6 (person) and LS-7 (planning), built locally but not pushed, together with the 0.6.0 jump once both reviews are positive.
- [ ] Before LS-8, make the os-user:in-process attribution honest, mark board.delete as human_only, let doors.json editColumns remove columns, and cut the client dependency to one constant.

### Later / parked (9)
- [ ] Add weather dependence to outdoor tasks and appointments in planning: conditions such as frost, rain, wind and temperature give hints and warn in advance.

### MCP and the capnp compiler (8)
- [ ] Make planning watchable: support watching `rows@1.0.0`, and separate scope on watch for labelled boards, in the next planning wave with stage 4 B1.
- [ ] Check fracindex for no_std and later move its rank code into fs-tasks-testdata (tasks_v1/rank.rs, without jitter); the flake itself is already fixed.

### New programs (composed of modules)
- [ ] Add planning task.claim and task.release commands; 'by' comes from the connection's person, AI or bot gets Forbidden, offline claims become Offers.
- [ ] Add scenario H5: one machine, one planning service, three persons (A claims, B gets Conflict, C sees it), labelled 'ohne Netz' (without network).
- [ ] Remove `_by` from items.rs:108 in planning; H4 and H5 stay locked until the Opus support-list section is done, H0–H3 go on under conditions.

### Rules and decisions of 27.11. (8a)
- [ ] Make planning start without a "me" anchor: the empty state reads, and the owner is fetched only at the first write, since me.create is idempotent.
- [ ] Finish the crud bundle: rerun review round 2 for person and planning, and route planning Items.edit through PlanningRules as create and delete already do.
- [ ] Apply the planning-no-anchor review items: test that undo and revert are refused in sample mode, shorten the no-owner test waits, and clarify the owner-unreachable message.
- [ ] Add TaskFilter.linkedTo to planning, for the follow-up question "implements decision X".
- [ ] Update fs-jscalendar consumers for the move to 0.1, including the planning words.rs match arms and the fs-tasks-core error.rs match arms.

### Scaffold and blueprint (2)
- [ ] Raise planning's fs-module-person minimum version, currently 0.0.3, to match the 0.3.x person client it is built against.
- [ ] After the tasks acceptance, implement WP2–WP5: planning task.create with parent, checklist@1.2.0 with parent, the features-abzug tool, and the per-program tree view.
- [ ] Clarify the board.create label hint in planning, add the value-from-other-field parameter type, and handle it in the menu field_of code; needs planning 0.2.1.
- [ ] Set the Windows target windows-targets: x86_64 in the next fs-modules-planning tag, after the WIN-FINALIZE and MSI proof; the release note states the real status.
- [ ] Add the Windows heartbeat in serve.rs (cfg windows, pipe test) to planning, then person, group and event; W2 before W4, socket security reviewed by Opus.
- [ ] Give planning real per-person rights for `may` (today only the owner over the socket); this comes with multi-user, groups and Kanidm.
- [ ] Finish planning REVIEW-b2 SOLL 4 (the page still loads all tasks before skip/limit) and SOLL 6 (description without Content-Type).
- [ ] Make `board` optional in planning `task.create` so the component's create gesture is accepted, and add the strict test "required param gives the ! channel" from forms.txt.
- [ ] Fix `Board::move_card_shown` and `Boards.moveCard` so the index counts like `invoke`, and add the test for moving down within the same column before tag 0.0.4.
