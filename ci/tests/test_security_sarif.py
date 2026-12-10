import unittest

from ci.security.sarif import blocking


def report(severity, level="warning"):
    rule = {"id": "r1", "properties": {"security-severity": severity}} if severity else {"id": "r1"}
    result = {"ruleId": "r1", "level": level, "message": {"text": "x"},
              "locations": [{"physicalLocation": {"artifactLocation": {"uri": "a.rs"}, "region": {"startLine": 3}}}]}
    return {"runs": [{"tool": {"driver": {"rules": [rule]}}, "results": [result]}]}


class SarifTest(unittest.TestCase):
    def test_medium_or_higher_security_findings_block(self):
        self.assertEqual(blocking(report("4.0")), ["a.rs:3: r1 (4.0): x"])
        self.assertEqual(len(blocking(report("9.8"))), 1)

    def test_low_security_findings_pass(self):
        self.assertEqual(blocking(report("3.9")), [])

    def test_error_level_blocks_even_with_low_severity(self):
        self.assertEqual(len(blocking(report("2.0", "error"))), 1)

    def test_errors_without_severity_block(self):
        self.assertEqual(len(blocking(report(None, "error"))), 1)
        self.assertEqual(blocking(report(None, "note")), [])

    def test_empty_report_passes(self):
        self.assertEqual(blocking({"runs": []}), [])
