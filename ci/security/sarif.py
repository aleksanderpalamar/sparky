import json
from pathlib import Path


THRESHOLD = 4.0


def severities(run):
    rules = run.get("tool", {}).get("driver", {}).get("rules", [])
    return {rule.get("id"): rule.get("properties", {}).get("security-severity") for rule in rules}


def location(result):
    places = result.get("locations") or [{}]
    physical = places[0].get("physicalLocation", {})
    uri = physical.get("artifactLocation", {}).get("uri", "?")
    return f"{uri}:{physical.get('region', {}).get('startLine', 0)}"


def describe(result, severity):
    label = f" ({severity})" if severity else ""
    return f"{location(result)}: {result.get('ruleId')}{label}: {result.get('message', {}).get('text', '')}"


def blocks(result, severity):
    if result.get("level") == "error":
        return True
    return severity is not None and float(severity) >= THRESHOLD


def blocking(report):
    found = []
    for run in report.get("runs", []):
        known = severities(run)
        for result in run.get("results", []):
            severity = known.get(result.get("ruleId"))
            if blocks(result, severity):
                found.append(describe(result, severity))
    return found


def blocking_in(directory):
    return [item for path in sorted(Path(directory).glob("*.sarif"))
            for item in blocking(json.loads(path.read_text()))]
