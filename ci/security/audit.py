from dataclasses import dataclass

from ci.security.rules import (
    CONTENT_RULES, DOCUMENTS, GATES, SELF, SENSITIVE_PATHS, WORKFLOWS, Verdict,
)


@dataclass(frozen=True)
class Finding:
    verdict: Verdict
    path: str
    line: int
    reason: str

    def describe(self):
        place = f"{self.path}:{self.line}" if self.line else self.path
        return f"[{self.verdict.value}] {place}: {self.reason}"


def matches(patterns, path):
    return any(pattern.search(path) for pattern in patterns)


def applies(rule, line):
    if rule.workflows_only and not WORKFLOWS.search(line.path):
        return False
    if rule.allowed_in == line.path:
        return False
    if not rule.in_documents and DOCUMENTS.search(line.path):
        return False
    return bool(rule.pattern.search(line.text))


def inspect_line(line):
    if matches(SELF, line.path):
        return []
    return [Finding(rule.verdict, line.path, line.number, rule.reason)
            for rule in CONTENT_RULES if applies(rule, line)]


def inspect_path(path):
    if not matches(SENSITIVE_PATHS, path):
        return []
    return [Finding(Verdict.REVIEW, path, 0, "arquivo sensível alterado")]


def audit(lines, paths):
    findings = [finding for line in lines for finding in inspect_line(line)]
    return findings + [finding for path in paths for finding in inspect_path(path)]


def gate_intact(read):
    return [path for path, markers in GATES.items()
            if not all(marker in (read(path) or "") for marker in markers)]
