from pathlib import Path
import re
import unittest


WORKFLOWS = Path(__file__).parents[2] / ".github/workflows"


def granted(block):
    return set(re.findall(r"^ +([a-z-]+): (read|write)$", block, re.M))


def job(source, name):
    return re.search(rf"^  {name}:\n((?:    .*\n|\n)+)", source, re.M).group(1)


class ReleasePermissionsTest(unittest.TestCase):
    def test_release_concede_o_que_o_job_de_seguranca_pede(self):
        gate = (WORKFLOWS / "quality-gate.yml").read_text()
        release = (WORKFLOWS / "release.yml").read_text()
        requested = granted(job(gate, "security"))
        self.assertIn(("actions", "read"), requested)
        self.assertEqual(granted(job(release, "quality")), requested)


if __name__ == "__main__":
    unittest.main()
