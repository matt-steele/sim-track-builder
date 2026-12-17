"""The one door to the network: byte ranges of remote files, and an offline fake.

Every network read in the ingest stage goes through a `Fetcher`. `HttpFetcher` reads
over HTTPS with ranged GETs (cloud-optimised GeoTIFFs are read a few tiles at a
time, never whole). `FakeFetcher` serves bytes from memory so every test runs offline
and can count what was read.
"""

from __future__ import annotations

import time
import urllib.error
import urllib.request
from collections.abc import Callable, Mapping
from dataclasses import dataclass, field
from typing import Protocol

from stb_plus import __version__

USER_AGENT = f"stb-plus/{__version__}"
"""Generic client name sent with every request; it carries no personal details."""
TIMEOUT_S = 30.0
"""Seconds to wait on one request before giving up on it."""
RETRIES = 3
"""Extra attempts after a failed request (network error or a 5xx answer)."""
BACKOFF_S = 1.0
"""Wait before the first retry; doubled before each later one."""
MAX_RANGE_BYTES = 64 * 1024 * 1024
"""Largest single read, so a crafted file offset cannot ask for gigabytes."""
HTTP_NOT_FOUND = 404
"""Status of a file the server does not have (an ocean tile, for example)."""
HTTP_PARTIAL = 206
"""Status of a ranged answer."""
HTTP_SERVER_ERROR = 500
"""Lowest status that counts as the server's fault and is worth retrying."""


class FetchError(OSError):
    """A remote read failed for good: after retries, or with an answer that makes no sense."""


class FetchRefusedError(FetchError):
    """The server refused the request (a 4xx other than 404); retrying will not help."""


class Fetcher(Protocol):
    """Reads byte ranges of remote files."""

    def read(self, url: str, start: int, length: int) -> bytes | None:
        """`length` bytes of `url` from offset `start`, fewer at the file's end.

        Returns None when the file does not exist. Raises FetchError when the read
        fails or `length` is over MAX_RANGE_BYTES.
        """
        ...


def check_range(start: int, length: int) -> None:
    """Raises FetchError unless `start` and `length` describe a sane, bounded read."""
    if start < 0 or length <= 0 or length > MAX_RANGE_BYTES:
        raise FetchError(f"refusing to read {length} bytes at offset {start}")


@dataclass
class HttpFetcher:
    """Ranged GETs over HTTP(S), with retries and backoff.

    Attributes:
        use_env_proxy: route requests through the proxy named by the environment
            (the default); tests against a local server turn it off.
        sleep: waits between retries; tests pass a stub so they do not wait.

    """

    use_env_proxy: bool = True
    sleep: Callable[[float], None] = time.sleep
    _opener: urllib.request.OpenerDirector = field(init=False, repr=False)

    def __post_init__(self) -> None:
        """Builds the opener once, with or without the environment's proxy."""
        proxies: dict[str, str] | None = None if self.use_env_proxy else {}
        self._opener = urllib.request.build_opener(urllib.request.ProxyHandler(proxies))

    def read(self, url: str, start: int, length: int) -> bytes | None:
        """See `Fetcher.read`."""
        check_range(start, length)
        delay = BACKOFF_S
        for attempt in range(RETRIES + 1):
            try:
                return self._get(url, start, length)
            except FetchRefusedError:
                raise
            except FetchError:
                # why: a timeout or a 5xx is often passing; a bad answer is retried too,
                # since a cut-off body looks the same.
                if attempt == RETRIES:
                    raise
            self.sleep(delay)
            delay *= 2
        raise FetchError(f"unreachable: {url}")  # pragma: no cover

    def _get(self, url: str, start: int, length: int) -> bytes | None:
        """One ranged GET; None for a 404, FetchError for any other failure."""
        # Step 1: ask for exactly the range wanted.
        headers = {"User-Agent": USER_AGENT, "Range": f"bytes={start}-{start + length - 1}"}
        request = urllib.request.Request(url, headers=headers)
        try:
            with self._opener.open(request, timeout=TIMEOUT_S) as answer:
                status: int = answer.status
                body: bytes = answer.read(MAX_RANGE_BYTES + 1)
        except urllib.error.HTTPError as error:
            if error.code == HTTP_NOT_FOUND:
                return None
            failure = FetchError if error.code >= HTTP_SERVER_ERROR else FetchRefusedError
            raise failure(f"{url}: HTTP {error.code}") from error
        except (urllib.error.URLError, TimeoutError, ConnectionError) as error:
            raise FetchError(f"{url}: {error}") from error
        # Step 2: a server that ignores Range sends the whole file; cut our part out.
        if status != HTTP_PARTIAL:
            if len(body) > MAX_RANGE_BYTES:
                raise FetchError(f"{url}: ignored the range and sent a file over the limit")
            body = body[start : start + length]
        if len(body) > length:
            raise FetchError(f"{url}: sent {len(body)} bytes for a {length}-byte range")
        return body


@dataclass
class FakeFetcher:
    """Serves files from memory, for offline tests.

    Attributes:
        files: the bytes of each URL it knows; any other URL reads as missing.
        reads: every (url, start, length) asked for, in order.

    """

    files: Mapping[str, bytes]
    reads: list[tuple[str, int, int]] = field(default_factory=list)

    def read(self, url: str, start: int, length: int) -> bytes | None:
        """See `Fetcher.read`."""
        check_range(start, length)
        self.reads.append((url, start, length))
        data = self.files.get(url)
        return None if data is None else data[start : start + length]
