"""Bounded retry for Qdrant HTTP probes during container startup.

Only transient transport failures and HTTP 502/503/504 are retried. Authentication
responses (401/403) and other application statuses are returned immediately so a
wrong key cannot be mistaken for a startup delay.
"""
from __future__ import annotations

import time
import urllib.error
import urllib.request


def request_status(
    url: str,
    headers: dict[str, str] | None = None,
    *,
    timeout_seconds: float = 5.0,
    retry_seconds: float = 45.0,
    retry_interval_seconds: float = 0.5,
) -> int:
    deadline = time.monotonic() + retry_seconds
    last_error: BaseException | None = None
    while True:
        request = urllib.request.Request(url, headers=headers or {})
        try:
            with urllib.request.urlopen(request, timeout=timeout_seconds) as response:
                return response.status
        except urllib.error.HTTPError as error:
            if error.code not in (502, 503, 504):
                return error.code
            last_error = error
        except (urllib.error.URLError, ConnectionError, TimeoutError, OSError) as error:
            last_error = error
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise RuntimeError(
                f"Qdrant HTTP endpoint did not become ready within {retry_seconds:.1f}s: {last_error}"
            ) from last_error
        time.sleep(min(retry_interval_seconds, remaining))
