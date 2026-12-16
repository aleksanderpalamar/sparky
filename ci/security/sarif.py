import json
from pathlib import Path


THRESHOLD = 4.0


class ReportError(ValueError):
    pass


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


def report_paths(directory, required):
    paths = sorted(path for path in Path(directory).glob("*.sarif") if path.is_file())
    missing = {f"{language}.sarif" for language in required} - {path.name for path in paths}
    if missing:
        raise ReportError(f"relatórios SARIF ausentes: {', '.join(sorted(missing))}.")
    if not paths:
        raise ReportError("relatórios SARIF ausentes: nenhum arquivo .sarif produzido.")
    return paths


def read_findings(path):
    try:
        report = json.loads(path.read_text(encoding="utf-8"))
        runs = report.get("runs")
        if report.get("version") != "2.1.0" or not isinstance(runs, list) or not runs:
            raise ValueError("esperado SARIF 2.1.0 com pelo menos uma execução")
        if not all(run["tool"]["driver"]["name"] for run in runs):
            raise ValueError("ferramenta de análise não identificada")
        return blocking(report)
    except (OSError, ValueError, TypeError, AttributeError, KeyError) as error:
        raise ReportError(f"SARIF inválido ({path.name}): {error}") from error


def blocking_in(directory, required=()):
    return [item for path in report_paths(directory, required) for item in read_findings(path)]
