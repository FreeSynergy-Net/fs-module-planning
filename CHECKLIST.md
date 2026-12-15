# Open work – fs-module-planning

These are the open items for this repo.

- [ ] No planning form declares the type it shows: the kit row "T source type: no declared form names its type" is a named skip in `ALLOWED_SKIPS` (tests/conformance.rs, tests/guarded_core/main.rs); declare the type in the forms, then remove the skip.
- [ ] Outcomes (TV-2) are in `fs-tasks-core` but no command ends a task through `Task::end` yet and no form shows the facts (why, where); the stored truth is the vendor member `freesynergy.net:outcome`; export mappings (JSCalendar, iCalendar) for `skipped` are not written yet; `who` should become the acting profile once PT-5 exists.
- [x] (2026-12-15) Outcome facts are typed: `Reason` and `Station` (blank = no value, parsed once) instead of bare strings in `OutcomeFacts` (advisor review N1, TV-2). Open: `Reason` as a full RFC 7807 problem (type, title, detail) when a command takes it.
- [x] (2026-12-15) Length bound for `Reason` and `Station` as data at the edge (3d N1, TV-2): `[facts] max_chars` in `data/outcomes.toml`, `TaskOutcomes::fact_limits().facts(reason, place)`; a command that takes the facts must go through it.
- [ ] Plan: the task ids in `TaskPlan` (`unplaced`, `doubts`) are bare strings (old module stock); give them a typed task reference when the task type moves to it (advisor nit, G2).
