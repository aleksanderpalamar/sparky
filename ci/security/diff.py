import codecs
import re
import subprocess
from dataclasses import dataclass


HUNK = re.compile(r"^@@ -\S+ \+(\d+)(?:,\d+)? @@")


@dataclass(frozen=True)
class Line:
    path: str
    number: int
    text: str


class Parser:
    def __init__(self):
        self.path = None
        self.number = 0
        self.in_hunk = False
        self.lines = []

    def feed(self, raw):
        if raw.startswith("diff --git "):
            self.path, self.in_hunk = None, False
            return
        hunk = HUNK.match(raw)
        if hunk:
            self.number, self.in_hunk = int(hunk[1]), True
            return
        if not self.in_hunk:
            self.header(raw)
            return
        self.body(raw)

    def header(self, raw):
        if raw.startswith("+++ "):
            self.path = target_path(raw[len("+++ "):])

    def body(self, raw):
        if raw.startswith("+") and self.path:
            self.lines.append(Line(self.path, self.number, raw[1:]))
            self.number += 1
        elif raw.startswith(" "):
            self.number += 1


def unquote(path):
    if not (path.startswith('"') and path.endswith('"')):
        return path
    escaped = path[1:-1].encode("utf-8")
    return codecs.escape_decode(escaped)[0].decode("utf-8", errors="replace")


def target_path(field):
    path = unquote(field)
    return path[len("b/"):] if path.startswith("b/") else None


def parse_added(diff):
    parser = Parser()
    for raw in diff.splitlines():
        parser.feed(raw)
    return parser.lines


def added_lines(base, head):
    output = subprocess.check_output(
        ["git", "diff", "-U0", "--no-color", "--no-ext-diff", "--find-renames", base, head],
        text=True, errors="replace",
    )
    return parse_added(output)
