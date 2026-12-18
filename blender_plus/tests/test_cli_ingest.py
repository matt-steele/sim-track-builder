"""`stb-plus ingest` (T-25; FR-18, FR-24), offline: a fake fetcher, then the cache."""

import io
import json
from argparse import Namespace

from ingest_tiles import fake_sources
from stb_plus.cli import EXIT_ERROR, EXIT_OK, main, run_ingest_command
from test_ingest_stage import document


def run(*argv):
    out = io.StringIO()
    return main(list(argv), out), out.getvalue()


def test_ingest_fetches_through_the_given_fetcher_then_main_reuses_the_cache(tmp_path):
    path = tmp_path / "doc.json"
    path.write_text(json.dumps(document()))
    args = Namespace(document=path, cache=tmp_path / "cache", spacing=50.0, margin=100.0)
    out = io.StringIO()
    assert run_ingest_command(args, out, fake_sources()) == EXIT_OK
    assert out.getvalue().startswith("fetched: ")
    # The same inputs through main hit the cache, so no network is touched.
    code, text = run(
        "ingest", str(path), "--cache", str(args.cache), "--spacing", "50", "--margin", "100"
    )
    assert code == EXIT_OK
    assert text.startswith("cached: ")
    assert "credit: ESA WorldCover" in text


def test_ingest_without_a_place_is_an_error(tmp_path):
    path = tmp_path / "doc.json"
    path.write_text(json.dumps({"meta": {}}))
    code, text = run("ingest", str(path), "--cache", str(tmp_path / "cache"))
    assert code == EXIT_ERROR
    assert "no place" in text
