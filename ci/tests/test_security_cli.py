import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
GATE = "    needs: [standards, rust, security]\n"
AUDIT = "  pull_request_target:\n        run: python3 -P -m ci.security audit --base x\n"


class SecurityGateIntegrationTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="sparky-security-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.environment = os.environ.copy()
        self.environment.update(PYTHONPATH=str(ROOT), GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")
        for name in ("GITHUB_EVENT_PATH", "GITHUB_EVENT_NAME", "GITHUB_TOKEN", "GITHUB_REPOSITORY"):
            self.environment.pop(name, None)
        self.git("init", "-q", "-b", "main")
        self.write(".github/workflows/quality-gate.yml", GATE)
        self.write(".github/workflows/security-audit.yml", AUDIT)
        self.write("src/lib.rs", "pub fn ready() {}\n")
        self.commit()
        self.base = self.git("rev-parse", "HEAD").strip()

    def git(self, *arguments):
        return subprocess.check_output([
            "git", "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false",
            "-c", "user.name=Gate Test", "-c", "user.email=ci@example.test", *arguments,
        ], cwd=self.root, env=self.environment, text=True)

    def write(self, path, content):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-qm", "fixture")

    def audit(self):
        return subprocess.run([sys.executable, "-P", "-m", "ci.security", "audit", "--base", self.base],
                              cwd=self.root, env=self.environment, capture_output=True, text=True, timeout=30)

    def pull_request(self):
        event = {"pull_request": {"number": 7, "base": {"ref": "main", "sha": self.base},
                                  "head": {"ref": "feat/x", "sha": "abc"}, "labels": []}}
        self.write("../event.json", json.dumps(event))
        self.environment.update(GITHUB_EVENT_NAME="pull_request", GITHUB_EVENT_PATH=str(self.root / "../event.json"))

    def test_ordinary_change_passes(self):
        self.write("src/lib.rs", "pub fn ready() -> u8 { 1 }\n")
        self.commit()
        self.assertEqual(self.audit().returncode, 0)

    def test_blocked_change_fails_even_outside_pull_requests(self):
        self.write("src/lib.rs", 'pub const K: &str = "-----BEGIN ' + 'RSA PRIVATE KEY-----";\n')
        self.commit()
        result = self.audit()
        self.assertEqual(result.returncode, 1)
        self.assertIn("chave privada", result.stderr)

    def test_sensitive_pull_request_without_review_is_blocked(self):
        self.write("src/lib.rs", 'pub fn run() { std::process::Command::new("ls"); }\n')
        self.commit()
        self.pull_request()
        result = self.audit()
        self.assertEqual(result.returncode, 1)
        self.assertIn("security-reviewed", result.stderr)

    def test_removing_the_security_job_is_blocked(self):
        self.write(".github/workflows/quality-gate.yml", "    needs: [standards, rust]\n")
        self.commit()
        result = self.audit()
        self.assertEqual(result.returncode, 1)
        self.assertIn("verificação de segurança removida", result.stderr)
