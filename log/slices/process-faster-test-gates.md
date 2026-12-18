# Process: faster test gates

**Done when:** all local gates run in about 6 minutes instead of about 40, with the same tests and checks

**Tickets:** none.

**Stack:** one PR.

## What changed

- Measured on 4 cores: the Python tests took about 25 min serially with coverage; the Blender tests about 12 min, of which about 10 were the scene-export byte-identity test (which CI already runs as its own job). The rest of the Blender suite takes 42 s.
- pytest-xdist in the dev extras; `check-all.sh` and CI's Windows and Python 3.11 jobs run `pytest -n auto`. Python tests now 4.5 min.
- `check-all.sh` leaves the scene-export test out unless `STB_PLUS_SCENE_EXPORT=1` (CI's own scene-export job is unchanged); `scripts/blender/test.sh tests/blender/test_x.py` runs only that file.
- All gates: 6 min locally (was about 40).

## Status

Open.

## Next

- Slowest Python tests (`--durations`): the erosion choice reaching the terrain (102 s), the fixtures' rubber loads (about 58 s each), the scatter on its final ground (58 s), terrain export and CLI export (about 51 s each). Sharing one built fixture between them (a session fixture) would cut the parallel run further, since these few set the wall time.
