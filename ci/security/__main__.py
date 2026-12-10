import argparse
import subprocess
import sys
from pathlib import Path

from ci.check import context
from ci.security.approval import LABEL, approved
from ci.security.audit import Finding, audit, gate_intact
from ci.security.diff import added_lines
from ci.security.github import GitHub
from ci.security.rules import GATE, Verdict
from ci.security.sarif import blocking_in


def changed(base, head):
    revision = [base, head] if head else [base]
    output = subprocess.check_output(["git", "diff", "--name-only", "-z", *revision], text=True)
    return [path for path in output.split("\0") if path]


def integrity():
    gate = Path(GATE)
    if gate.exists() and gate_intact(gate.read_text()):
        return []
    return [Finding(Verdict.BLOCK, GATE, 0, "job de segurança removido do Quality Gate")]


def human_approval(event):
    request = event.get("pull_request")
    if request is None:
        return True
    github = GitHub.from_env()
    if github is None:
        return False
    events = github.label_events(request["number"])
    return approved(events, github.pushed_at(request["head"]["sha"]))


def report(findings):
    for finding in findings:
        print(finding.describe(), file=sys.stderr)


def run_audit(arguments):
    base, head, event = context(arguments)
    findings = audit(added_lines(base, head), changed(base, head)) + integrity()
    report(findings)
    verdicts = {finding.verdict for finding in findings}
    if Verdict.BLOCK in verdicts:
        print("Reprovado: alteração proibida pela política de segurança.", file=sys.stderr)
        return 1
    if Verdict.REVIEW in verdicts and not human_approval(event):
        print(f"Bloqueado: alterações sensíveis exigem o label '{LABEL}' aplicado por um mantenedor "
              "depois do último push.", file=sys.stderr)
        return 1
    print("Auditoria de segurança aprovada.")
    return 0


def run_sarif(arguments):
    found = blocking_in(arguments.directory)
    for item in found:
        print(item, file=sys.stderr)
    if found:
        print("Reprovado: a análise estática encontrou falhas de segurança.", file=sys.stderr)
        return 1
    print("Análise estática sem falhas de segurança.")
    return 0


def main():
    parser = argparse.ArgumentParser(prog="ci.security")
    commands = parser.add_subparsers(dest="command", required=True)
    audit_command = commands.add_parser("audit")
    audit_command.add_argument("--base")
    audit_command.add_argument("--worktree", action="store_true")
    audit_command.set_defaults(handler=run_audit)
    sarif_command = commands.add_parser("sarif")
    sarif_command.add_argument("directory")
    sarif_command.set_defaults(handler=run_sarif)
    arguments = parser.parse_args()
    return arguments.handler(arguments)


if __name__ == "__main__":
    sys.exit(main())
