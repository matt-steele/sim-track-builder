"""The network door (T-23; FR-18, NFR-12): ranged reads, retries, 404s, limits, the fake.

The HTTP tests run against a server on localhost, so they stay offline.
"""

import http.server
import threading
from typing import ClassVar

import pytest

from stb_plus.ingest import FakeFetcher, FetchError, FetchRefusedError, HttpFetcher
from stb_plus.ingest.fetch import MAX_RANGE_BYTES, RETRIES, USER_AGENT

BODY = bytes(range(256)) * 4


class Handler(http.server.BaseHTTPRequestHandler):
    """Serves BODY at /ranged (honours Range), /whole (ignores it), and failures."""

    failures_left = 0
    seen_agents: ClassVar[list] = []

    def do_GET(self):
        Handler.seen_agents.append(self.headers.get("User-Agent"))
        if self.path == "/flaky" and Handler.failures_left > 0:
            Handler.failures_left -= 1
            self.send_error(503)
            return
        if self.path in ("/missing", "/forbidden", "/broken"):
            self.send_error({"/missing": 404, "/forbidden": 403, "/broken": 500}[self.path])
            return
        if self.path == "/long":
            self._send(206, BODY)  # sends more than the range asked for
            return
        if self.path == "/whole":
            self._send(200, BODY)
            return
        first, last = self.headers["Range"].removeprefix("bytes=").split("-")
        self._send(206, BODY[int(first) : int(last) + 1])

    def _send(self, status, body):
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


@pytest.fixture(scope="module")
def server():
    httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    yield f"http://127.0.0.1:{httpd.server_address[1]}"
    httpd.shutdown()
    httpd.server_close()
    thread.join()


def fetcher(waits=None):
    return HttpFetcher(use_env_proxy=False, sleep=(waits.append if waits is not None else print))


def test_reads_a_range_and_sends_the_generic_agent(server):
    assert fetcher().read(f"{server}/ranged", 10, 5) == BODY[10:15]
    assert Handler.seen_agents[-1] == USER_AGENT


def test_cuts_the_range_from_a_server_that_ignores_it(server):
    assert fetcher().read(f"{server}/whole", 1000, 100) == BODY[1000:1024]


def test_missing_file_reads_as_none(server):
    assert fetcher().read(f"{server}/missing", 0, 4) is None


def test_refusal_is_not_retried(server):
    waits = []
    with pytest.raises(FetchRefusedError):
        fetcher(waits).read(f"{server}/forbidden", 0, 4)
    assert waits == []


def test_server_errors_are_retried_with_doubling_waits(server):
    Handler.failures_left = 2
    waits = []
    assert fetcher(waits).read(f"{server}/flaky", 0, 3) == BODY[:3]
    assert waits == [1.0, 2.0]


def test_gives_up_after_the_retries(server):
    waits = []
    with pytest.raises(FetchError, match="HTTP 500"):
        fetcher(waits).read(f"{server}/broken", 0, 4)
    assert len(waits) == RETRIES


def test_an_overlong_answer_is_an_error(server):
    with pytest.raises(FetchError, match="sent"):
        fetcher([]).read(f"{server}/long", 0, 4)


def test_unreachable_host_is_a_fetch_error():
    with pytest.raises(FetchError):
        fetcher([]).read("http://127.0.0.1:9/nothing", 0, 4)


def test_env_proxy_opener_is_built_by_default():
    assert HttpFetcher()._opener is not None


@pytest.mark.parametrize(("start", "length"), [(-1, 4), (0, 0), (0, MAX_RANGE_BYTES + 1)])
def test_insane_ranges_are_refused_before_any_request(start, length):
    with pytest.raises(FetchError):
        HttpFetcher().read("https://example.invalid/x", start, length)
    with pytest.raises(FetchError):
        FakeFetcher({}).read("u", start, length)


def test_fake_serves_slices_counts_reads_and_misses():
    fake = FakeFetcher({"u": BODY})
    assert fake.read("u", 1020, 10) == BODY[1020:]
    assert fake.read("v", 0, 1) is None
    assert fake.reads == [("u", 1020, 10), ("v", 0, 1)]
