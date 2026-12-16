import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

from ci.security.approval import LABEL, approved
from ci.security.audit import Finding, audit, gate_intact
from ci.security.diff import added_lines
from ci.security.github import GitHub
from ci.security.rules import Verdict
from ci.security.sarif import ReportError, blocking_in


def load_event():
    path = os.environ.get("GITHUB_EVENT_PATH")
    return json.loads(Path(path).read_text()) if path else {}


def changed(base, head):
    output = subprocess.check_output(["git", "diff", "--name-only", "-z", base, head], text=True)
    return [path for path in output.split("\0") if path]


def reader(head):
    def read(path):
        result = subprocess.run(["git", "show", f"{head}:{path}"], capture_output=True, text=True)
        return result.stdout if result.returncode == 0 else None
    return read


def integrity(head):
    return [Finding(Verdict.BLOCK, path, 0, "verificação de segurança removida ou alterada")
            for path in gate_intact(reader(head))]


def human_approval(event):
    request = event.get("pull_request")
    if request is None:
        return True
    github = GitHub.from_env()
    if github is None:
        return False
    events = github.label_events(request["number"])
    return approved(events, github.pushed_at(request["head"]["sha"]), github.maintainer)


def report(findings):
    for finding in findings:
        print(finding.describe(), file=sys.stderr)


def merge_base(base, head):
    return subprocess.check_output(["git", "merge-base", base, head], text=True).strip()


def run_audit(arguments):
    head = arguments.head
    base = merge_base(arguments.base, head)
    findings = audit(added_lines(base, head), changed(base, head)) + integrity(head)
    report(findings)
    verdicts = {finding.verdict for finding in findings}
    if Verdict.BLOCK in verdicts:
        print("Reprovado: alteração proibida pela política de segurança.", file=sys.stderr)
        return 1
    if Verdict.REVIEW in verdicts and not human_approval(load_event()):
        print(f"Bloqueado: alterações sensíveis exigem o label '{LABEL}' aplicado por um mantenedor "
              "humano depois do último push.", file=sys.stderr)
        return 1
    print("Auditoria de segurança aprovada.")
    return 0


def run_sarif(arguments):
    try:
        found = blocking_in(arguments.directory, arguments.require)
    except ReportError as error:
        print(f"Reprovado: {error}", file=sys.stderr)
        return 1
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
    audit_command.add_argument("--base", required=True)
    audit_command.add_argument("--head", default="HEAD")
    audit_command.set_defaults(handler=run_audit)
    sarif_command = commands.add_parser("sarif")
    sarif_command.add_argument("directory")
    sarif_command.add_argument("--require", nargs="+", default=(), metavar="LANGUAGE")
    sarif_command.set_defaults(handler=run_sarif)
    arguments = parser.parse_args()
    return arguments.handler(arguments)


if __name__ == "__main__":
    sys.exit(main())
