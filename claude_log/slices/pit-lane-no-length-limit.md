# Pit lane: no length limit (T-261)

**Done when:** A pit lane of any length on any straight shows no length warning

**Status:** merged (PR #486)

## What exists now

The `ShortStraight` pit warning and `pit/short_straight.rs` are removed, so a pit lane
may be any length whatever the straight it starts on. A new lane is still fitted to its
straight when added (`pit::fitted`, the squeeze). Test: `editor/pit_state/tests.rs`.

## Follow-ups

- None.
