"""Shared HTTP helpers for first-party network tools."""

from __future__ import annotations

import ssl
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass, field
from typing import Dict, List, Mapping, Optional, Tuple


def normalize_url(url: str, *, default_scheme: str = "https") -> str:
    url = (url or "").strip()
    if not url:
        return url
    if "://" not in url:
        return f"{default_scheme}://{url}"
    return url


def ssl_context(*, insecure: bool = False) -> ssl.SSLContext:
    ctx = ssl.create_default_context()
    if insecure:
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE
    return ctx


def require_authorized(authorized: bool, tool: str) -> Optional[str]:
    """Return an error message if authorization gate fails."""
    if authorized:
        return None
    return (
        f"{tool} requires --i-am-authorized for active network checks "
        "(authorized testing only)"
    )


@dataclass
class HttpResponse:
    url: str
    status: int
    headers: Dict[str, str]
    body: bytes = b""
    error: Optional[str] = None
    set_cookies: List[str] = field(default_factory=list)

    @property
    def text(self) -> str:
        return self.body.decode("utf-8", errors="replace")

    def header(self, name: str, default: str = "") -> str:
        lower = {k.lower(): v for k, v in self.headers.items()}
        return lower.get(name.lower(), default)


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):  # noqa: N802
        return None


def http_request(
    url: str,
    *,
    method: str = "GET",
    headers: Optional[Mapping[str, str]] = None,
    timeout: float = 10.0,
    insecure: bool = False,
    follow_redirects: bool = False,
    body: Optional[bytes] = None,
    user_agent: str = "CyberSecOS/1.2.0",
    max_body: int = 512_000,
) -> HttpResponse:
    """Perform an HTTP(S) request with correct SSL context wiring for modern Python."""
    url = normalize_url(url)
    hdrs = {"User-Agent": user_agent}
    if headers:
        hdrs.update(dict(headers))

    ctx = ssl_context(insecure=insecure)
    handlers: List[urllib.request.BaseHandler] = [urllib.request.HTTPSHandler(context=ctx)]
    if not follow_redirects:
        handlers.append(_NoRedirect())
    opener = urllib.request.build_opener(*handlers)

    req = urllib.request.Request(url, data=body, method=method.upper(), headers=hdrs)
    try:
        with opener.open(req, timeout=timeout) as resp:
            raw = resp.read(max_body + 1)
            if len(raw) > max_body:
                raw = raw[:max_body]
            resp_headers = {k: v for k, v in resp.headers.items()}
            cookies = _set_cookies(resp.headers)
            return HttpResponse(
                url=resp.geturl() if follow_redirects else url,
                status=getattr(resp, "status", 200) or 200,
                headers=resp_headers,
                body=raw,
                set_cookies=cookies,
            )
    except urllib.error.HTTPError as e:
        raw = b""
        try:
            raw = e.read(max_body)
        except Exception:
            pass
        resp_headers = {k: v for k, v in e.headers.items()} if e.headers else {}
        return HttpResponse(
            url=url,
            status=e.code,
            headers=resp_headers,
            body=raw,
            set_cookies=_set_cookies(e.headers) if e.headers else [],
        )
    except Exception as exc:
        return HttpResponse(url=url, status=0, headers={}, error=str(exc))


def _set_cookies(headers) -> List[str]:
    if headers is None:
        return []
    if hasattr(headers, "get_all"):
        vals = headers.get_all("Set-Cookie") or []
        return list(vals)
    raw = headers.get("Set-Cookie")
    return [raw] if raw else []


def origin_for(url: str, *, spoof: Optional[str] = None) -> Tuple[str, str]:
    """Return (origin, host) for CORS probes."""
    p = urllib.parse.urlparse(normalize_url(url))
    host = p.hostname or ""
    if spoof is not None:
        return spoof, host
    scheme = p.scheme or "https"
    netloc = p.netloc or host
    return f"{scheme}://{netloc}", host
