# Open work – fs-module-planning

These are the open items for this repo.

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
