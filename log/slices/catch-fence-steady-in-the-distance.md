# Catch fence: steady in the distance

**Done when:** the chain-link fence's mip levels keep their wires at least two texels wide, so the fence no longer shimmers down a long straight

**Tickets:** T-128.

**Stack:** #107 (merged), follow-up with the format check and test.

## What changed

## Status

## Next

## What to check in AC
Look down Larkspur Downs' main straight (and Cholla's fenced stretches). The fence lines should hold steady, with no flicker. Far away the chain link now fades out as a whole instead of sparkling; posts stay. If it vanishes too close, tell us and we lower `BLANK_BELOW_PX` in `core/dds_chain.py`.
