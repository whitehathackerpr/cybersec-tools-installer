"""PluginBase wrappers for all first-party tools."""

from __future__ import annotations

from . import (
    authprobe,
    encoder,
    hashident,
    headers,
    jwt_tool,
    offensive_launch,
    passcheck,
    recon,
    scope,
    secrets,
    subnet,
    tls_tool,
    urlx,
    webscan,
)
from .plugin_adapter import make_plugin

ReconPlugin = make_plugin(
    plugin_id="cybersec-recon",
    name="CyberSec Recon",
    description="Hardened multi-module reconnaissance",
    main_fn=recon.main,
    capabilities=["dns-recon", "port-scan", "http-audit", "tls-inspect", "rdap", "findings"],
)
HashidentPlugin = make_plugin(
    plugin_id="cybersec-hashident",
    name="CyberSec Hash Ident",
    description="Ranked hash and token identification",
    main_fn=hashident.main,
    capabilities=["hash-identify", "token-detect"],
    permissions=["process:spawn", "fs:read"],
)
EncoderPlugin = make_plugin(
    plugin_id="cybersec-encoder",
    name="CyberSec Encoder",
    description="Chainable multi-codec encoder/decoder",
    main_fn=encoder.main,
    capabilities=["encode", "decode", "chain", "detect"],
    permissions=["process:spawn", "fs:read"],
)
SubnetPlugin = make_plugin(
    plugin_id="cybersec-subnet",
    name="CyberSec Subnet",
    description="CIDR calculator and discovery",
    main_fn=subnet.main,
    capabilities=["cidr-calc", "expand", "split", "summarize", "host-discovery"],
)
JwtPlugin = make_plugin(
    plugin_id="cybersec-jwt",
    name="CyberSec JWT",
    description="JWT decode and security inspection",
    main_fn=jwt_tool.main,
    capabilities=["jwt-decode", "jwt-audit", "findings"],
    permissions=["process:spawn", "fs:read"],
)
SecretsPlugin = make_plugin(
    plugin_id="cybersec-secrets",
    name="CyberSec Secrets",
    description="Secrets scanner for files and directories",
    main_fn=secrets.main,
    capabilities=["secrets-scan", "entropy", "findings"],
    permissions=["process:spawn", "fs:read"],
)
HeadersPlugin = make_plugin(
    plugin_id="cybersec-headers",
    name="CyberSec Headers",
    description="HTTP security header auditor",
    main_fn=headers.main,
    capabilities=["header-audit", "cookie-audit", "findings"],
)
UrlxPlugin = make_plugin(
    plugin_id="cybersec-urlx",
    name="CyberSec URLx",
    description="URL unfurl and phishing heuristics",
    main_fn=urlx.main,
    capabilities=["url-parse", "redirect-follow", "phishing-heuristics", "findings"],
)
TlsPlugin = make_plugin(
    plugin_id="cybersec-tls",
    name="CyberSec TLS",
    description="TLS certificate and protocol inspector",
    main_fn=tls_tool.main,
    capabilities=["tls-inspect", "cert-expiry", "findings"],
)
PasscheckPlugin = make_plugin(
    plugin_id="cybersec-passcheck",
    name="CyberSec Passcheck",
    description="Password strength and optional HIBP check",
    main_fn=passcheck.main,
    capabilities=["password-strength", "hibp-kanon", "findings"],
)
ScopePlugin = make_plugin(
    plugin_id="cybersec-scope",
    name="CyberSec Scope",
    description="Engagement scope allow/deny guardrail",
    main_fn=scope.main,
    capabilities=["scope-check", "allowlist", "denylist", "findings"],
    permissions=["process:spawn", "fs:read"],
)
WebscanPlugin = make_plugin(
    plugin_id="cybersec-webscan",
    name="CyberSec Webscan",
    description="Authorized modular web assessment scanner",
    main_fn=webscan.main,
    capabilities=["cors-audit", "open-redirect", "http-methods", "tech-fingerprint", "path-discovery", "findings"],
)
AuthprobePlugin = make_plugin(
    plugin_id="cybersec-authprobe",
    name="CyberSec Authprobe",
    description="Auth surface discovery without credential attacks",
    main_fn=authprobe.main,
    capabilities=["auth-discovery", "login-form-detect", "findings"],
)
MsfPlugin = make_plugin(
    plugin_id="cybersec-msf",
    name="CyberSec MSF",
    description="Authorized Metasploit pass-through launcher",
    main_fn=offensive_launch.main_msf,
    capabilities=["metasploit-launch", "authorized-only"],
)
BruteforcePlugin = make_plugin(
    plugin_id="cybersec-bruteforce",
    name="CyberSec Bruteforce",
    description="Authorized Hydra pass-through launcher",
    main_fn=offensive_launch.main_bruteforce,
    capabilities=["bruteforce-launch", "authorized-only"],
)
SqliPlugin = make_plugin(
    plugin_id="cybersec-sqli",
    name="CyberSec SQLi",
    description="Authorized sqlmap pass-through launcher",
    main_fn=offensive_launch.main_sqli,
    capabilities=["sqli-launch", "authorized-only"],
)

ALL_PLUGINS = [
    ReconPlugin,
    HashidentPlugin,
    EncoderPlugin,
    SubnetPlugin,
    JwtPlugin,
    SecretsPlugin,
    HeadersPlugin,
    UrlxPlugin,
    TlsPlugin,
    PasscheckPlugin,
    ScopePlugin,
    WebscanPlugin,
    AuthprobePlugin,
    MsfPlugin,
    BruteforcePlugin,
    SqliPlugin,
]
