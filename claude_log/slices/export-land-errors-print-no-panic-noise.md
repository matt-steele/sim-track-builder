# Export: land errors print no panic noise (T-255)

**Done when:** an export that fails on crossing land edges prints only the friendly error, no panic message

**Status:** in progress

## What exists now

`ground::land::quiet::quiet_catch` runs the spade constraint split and returns `None` on a panic
without printing it: one process-wide hook, installed once, skips the message only on a thread that is
inside the call (a thread-local flag), and passes every other panic to the previous hook.

## Follow-ups

None.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
