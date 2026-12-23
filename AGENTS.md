# Voidwave

Work in the original checkout only. Never create a worktree, clone, or separate
checkout. Preserve owner edits, including untracked files. No destructive Git
cleanup, force pushes, protection bypasses, tags or releases.

For an explicit development, rewrite, resume, optimization or audit command,
follow WORKFLOW.md. Never start a loop from startup, CI, a timer or a status
request. Only the coordinating session changes Git refs, stages, commits,
owns .scratch and runs integration commands. Workers stay on the current
branch, write only assigned files and never delegate. Use the active model
unless the owner explicitly selects another in chat.

For visible UI changes, parity audits and UI reviews, inspect the affected
frames, components and prototype links in
[Voidwave-Apple.figcraft](docs/design/Voidwave-Apple.figcraft) before planning
or evaluating the UI. It is the sole design authority for Mobile and Desktop.
Follow [the UI checks](WORKFLOW.md#acuan-ui). Use Flutter for behavior only.
Mark missing design evidence BLOCKED. Never edit the design to pass a check.

## Engineering and review rules

- Give each module one reason to change. Keep lib.rs as composition root.
  Extract a touched responsibility from a mixed module before expanding it.
  Reject a type that owns UI, transport, persistence and playback policy.
  Moving its methods across files while retaining shared mutable state fails.
- UI sends commands and renders snapshots. Domain transitions are deterministic
  and depend on neither Rune nor platform, network or storage APIs. Put effects
  behind narrow adapters. Keep dependencies acyclic; introduce a trait only
  for a concrete boundary. No global mutable service locator.
- One owner serializes playback transitions. Use enums for exclusive states,
  explicit errors and cancellation, bounded queues and stale-result checks.
  No blocking I/O on UI/audio threads, panic across FFI, or unchecked external
  data. Document unsafe invariants and test failure and teardown paths.
- Prefer small functions, early returns and exhaustive matches. Reject nested
  callback chains, duplicate policy, implicit state coupling and new unjustified
  complexity warnings. Split by behavior, not arbitrary line counts.
- Test observable contracts and regressions. Never weaken tests, CI or gates
  to pass a run. Review the dependency direction, ownership, failure paths,
  performance and test evidence for every affected boundary. Record concrete
  findings with file, line, scenario and required fix.
