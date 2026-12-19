"""Rnpm experiment: simulate an update decision, never touch a lockfile."""
import json
import re
from http.client import HTTPException
from advice import explain


def assess(name, current, candidate, digest, checks, summary, *, review=explain):
    required = {"opt_in", "approved", "integrity", "license", "same_dependencies",
                "no_scripts", "tests", "rollback_ready", "unmodified_lock"}
    if any(checks.get(key) is not True for key in required):
        return "hold"
    version = re.compile(r"([1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})")
    a, b = version.fullmatch(current), version.fullmatch(candidate)
    if not a or not b or a.groups()[:2] != b.groups()[:2] or int(b[3]) <= int(a[3]):
        return "hold"
    if not re.fullmatch("[a-f0-9]{64}", digest):
        return "hold"
    if not isinstance(summary, str) or not summary.strip():
        return "hold"
    try:
        text = review([dict(name=name, version=candidate,
                            evidence=f"from={current} sha256={digest} diff={summary}")],
                      task="Return only JSON with name, version, sha256 and risk (low or review). If evidence is insufficient, choose review.")
        expected = dict(name=name, version=candidate, sha256=digest, risk="low")
        if json.loads(text) == expected:
            return "eligible"
    except (HTTPException, OSError, RuntimeError, ValueError, TypeError):
        pass
    return "hold"
