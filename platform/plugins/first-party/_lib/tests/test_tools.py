"""Pytest goldens for cybersec_tools (offline / no live network)."""

from __future__ import annotations

import base64
import json
import sys
from pathlib import Path

import pytest

LIB = Path(__file__).resolve().parents[1]
if str(LIB) not in sys.path:
    sys.path.insert(0, str(LIB))

from cybersec_tools.common import envelope
from cybersec_tools.encoder import apply_chain, autodect
from cybersec_tools.hashident import identify_hash
from cybersec_tools.jwt_tool import inspect_jwt
from cybersec_tools.passcheck import analyze as pass_analyze
from cybersec_tools.scope import check_targets
from cybersec_tools.subnet import calculate, expand, summarize


def test_envelope_schema():
    env = envelope("t", {"x": 1}, ok=True, version="1.1.0")
    assert set(env.keys()) >= {"tool", "version", "ok", "data", "errors", "findings", "meta"}
    assert env["tool"] == "t"
    assert env["ok"] is True


def test_hashident_md5_ranked():
    matches = identify_hash("5f4dcc3b5aa765d61d8327deb882cf99")
    assert matches
    types = [m["type"] for m in matches]
    assert "MD5" in types
    assert matches[0]["confidence"] >= matches[-1]["confidence"]
    assert "ambiguity_group" in matches[0]
    assert "hashcat" in matches[0] and "john" in matches[0]


def test_hashident_bcrypt():
    h = "$2a$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy"
    matches = identify_hash(h)
    assert matches[0]["type"] == "Bcrypt"
    assert matches[0]["confidence"] >= 90


def test_encoder_chain_and_list_ascii():
    out = apply_chain("base64,hex", "hi", decode=False)
    assert isinstance(out, str)
    roundtrip = apply_chain("base64,hex", out, decode=True)
    assert roundtrip == b"hi" or roundtrip == "hi" or (isinstance(roundtrip, bytes) and roundtrip == b"hi")
    # detect base64
    b64 = base64.b64encode(b"hello world").decode()
    cands = autodect(b64)
    assert cands and cands[0]["codec"] == "base64"


def test_subnet_calc_and_expand_cap():
    data = calculate("192.168.1.0/24")
    assert data["total_addresses"] == 256
    assert "RFC1918/private" in data["tags"]
    huge = expand("10.0.0.0/8", force=False)
    assert "error" in huge
    small = expand("192.168.1.0/30", force=False)
    assert small["count"] == 4


def test_subnet_summarize():
    out = summarize(["192.168.0.0/24", "192.168.1.0/24"])
    assert out["summarized"] == ["192.168.0.0/23"]


def test_jwt_alg_none():
    header = base64.urlsafe_b64encode(b'{"alg":"none","typ":"JWT"}').decode().rstrip("=")
    payload = base64.urlsafe_b64encode(b'{"sub":"1","roles":["admin"]}').decode().rstrip("=")
    token = f"{header}.{payload}."
    result = inspect_jwt(token)
    titles = [f["title"] for f in result["findings"]]
    assert any("alg=none" in t for t in titles)
    assert "admin" in result["data"]["roles"]


def test_passcheck_weak():
    result = pass_analyze("password", check_hibp=False)
    assert result["data"]["strength"] in ("very_weak", "weak")
    assert result["findings"]


def test_scope_allow_deny(tmp_path: Path):
    scope = {"allow": ["*.example.com", "10.0.0.0/8"], "deny": ["admin.example.com"]}
    result = check_targets(["app.example.com", "admin.example.com", "evil.com", "10.1.2.3"], scope)
    by = {r["target"]: r["status"] for r in result["data"]["results"]}
    assert by["app.example.com"] == "in_scope"
    assert by["admin.example.com"] == "denied"
    assert by["evil.com"] == "out_of_scope"
    assert by["10.1.2.3"] == "in_scope"
    assert result["ok"] is False


def test_cli_hashident_json(tmp_path: Path):
    from cybersec_tools.hashident import main

    out = tmp_path / "out.json"
    code = main(["5f4dcc3b5aa765d61d8327deb882cf99", "--json", "-o", str(out)])
    assert code == 0
    data = json.loads(out.read_text(encoding="utf-8"))
    assert data["tool"] == "cybersec-hashident"
    assert data["data"]["results"]
