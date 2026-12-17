"""Live read of the real open sources at Cholla's anchor (T-25; FR-18). Opt-in.

Network tests stay out of CI. Run them on purpose with:

    STB_PLUS_LIVE_INGEST=1 python -m pytest tests/test_ingest_live.py
"""

import json
import os
from pathlib import Path

import numpy as np
import pytest

from stb_plus.ingest import ArtefactCache, HttpFetcher, run_ingest

LIVE = os.environ.get("STB_PLUS_LIVE_INGEST") == "1"
CHOLLA = Path(__file__).resolve().parents[1] / "contract/fixtures/cholla_ridge_r2"
# why: opt-in by design (dev bible: network and large data tests run on request).
pytestmark = pytest.mark.skipif(not LIVE, reason="set STB_PLUS_LIVE_INGEST=1 to read the network")


def test_cholla_anchor_reads_real_heights_and_classes(tmp_path):
    document = json.loads((CHOLLA / "cholla_ridge.stb-intermediate.json").read_text())
    result = run_ingest(document, ArtefactCache(tmp_path), HttpFetcher())
    heights = result.artefact.heights
    # 34.90 N, 117.85 W is a desert basin near 690 m; the track's own relief is invented.
    assert 600 < float(heights.min()) < float(heights.max()) < 800
    assert result.notes == ()
    classes = set(np.unique(result.artefact.land_cover).tolist())
    assert 60 in classes
    assert classes <= set(result.artefact.classes)
