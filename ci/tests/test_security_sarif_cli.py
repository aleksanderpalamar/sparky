import json
from pathlib import Path
import re
import shlex
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = (ROOT / ".github/workflows/quality-gate.yml").read_text()
SARIF_COMMAND = re.search(r"^\s*run: (python3 -m ci\.security sarif .+)$", WORKFLOW, re.M)[1]
LANGUAGES = tuple(word.strip() for word in re.search(r"^\s*languages: (.+)$", WORKFLOW, re.M)[1].split(","))


class SarifCliTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="sparky-sarif-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name) / "codeql"

    def write(self, language, results=()):
        self.root.mkdir(exist_ok=True)
        report = {"version": "2.1.0", "runs": [
            {"tool": {"driver": {"name": "CodeQL"}}, "results": list(results)},
        ]}
        (self.root / f"{language}.sarif").write_text(json.dumps(report), encoding="utf-8")

    def run_gate(self):
        command = shlex.split(SARIF_COMMAND)
        command[0] = sys.executable
        command[4] = str(self.root)
        return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=20)

    def assert_missing(self, result, languages):
        self.assertEqual(result.returncode, 1, result)
        self.assertIn("ausentes", result.stderr)
        for language in languages:
            self.assertIn(f"{language}.sarif", result.stderr)
        self.assertNotIn("sem falhas", result.stdout)

    def test_missing_output_directory_fails(self):
        self.assert_missing(self.run_gate(), LANGUAGES)

    def test_empty_output_directory_fails(self):
        self.root.mkdir()
        self.assert_missing(self.run_gate(), LANGUAGES)

    def test_missing_language_fails_even_with_other_reports(self):
        for missing in LANGUAGES:
            with self.subTest(language=missing):
                for language in LANGUAGES:
                    self.write(language)
                (self.root / f"{missing}.sarif").unlink()
                self.write("unrelated")
                self.assert_missing(self.run_gate(), [missing])

    def test_clean_reports_for_all_languages_pass(self):
        for language in LANGUAGES:
            self.write(language)
        result = self.run_gate()
        self.assertEqual(result.returncode, 0, result)
        self.assertIn("sem falhas", result.stdout)

    def test_blocking_finding_still_fails(self):
        for language in LANGUAGES:
            self.write(language)
        self.write(LANGUAGES[0], [{"ruleId": "test-finding", "level": "error"}])
        result = self.run_gate()
        self.assertEqual(result.returncode, 1, result)
        self.assertIn("test-finding", result.stderr)

    def test_reports_without_analysis_runs_are_rejected(self):
        for language in LANGUAGES:
            self.write(language)
        (self.root / f"{LANGUAGES[0]}.sarif").write_text('{"version":"2.1.0","runs":[]}')
        result = self.run_gate()
        self.assertEqual(result.returncode, 1, result)
        self.assertIn("inválido", result.stderr)

    def test_invalid_json_reports_are_rejected_without_traceback(self):
        for language in LANGUAGES:
            self.write(language)
        (self.root / f"{LANGUAGES[0]}.sarif").write_text("{")
        result = self.run_gate()
        self.assertEqual(result.returncode, 1, result)
        self.assertIn("inválido", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
