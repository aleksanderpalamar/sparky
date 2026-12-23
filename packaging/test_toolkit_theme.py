from pathlib import Path
import re
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
BINARY = "target/release/sparky-toolkit"


class ToolkitThemeTest(unittest.TestCase):
    def setUp(self):
        manifest = ROOT / "crates/sparky-compositor/Cargo.toml"
        self.metadata = tomllib.loads(manifest.read_text())["package"]["metadata"]
        self.pkgbuild = (ROOT / "packaging/arch/PKGBUILD").read_text()

    def test_deb_e_rpm_incluem_o_gerador_do_tema_gtk_e_qt(self):
        deb = [item[0] for item in self.metadata["deb"]["assets"]]
        rpm = [item["source"] for item in self.metadata["generate-rpm"]["assets"]]
        self.assertIn(BINARY, deb)
        self.assertIn(BINARY, rpm)

    def test_arch_e_build_portavel_compilam_o_gerador(self):
        loop = re.search(r"for binary in ([^;]*); do", self.pkgbuild)
        self.assertIsNotNone(loop)
        self.assertIn("sparky-toolkit", loop.group(1).split())
        source = (ROOT / "packaging/build.sh").read_text()
        binaries = re.search(r"^binaries=\((.*)\)$", source, re.M)
        self.assertIsNotNone(binaries)
        self.assertIn("sparky-toolkit", binaries.group(1).split())

    def test_qt6ct_e_dependencia_opcional_nos_tres_pacotes(self):
        self.assertRegex(self.pkgbuild, r"'qt6ct: ")
        deb = [name.strip() for name in self.metadata["deb"]["recommends"].split(",")]
        self.assertIn("qt6ct", deb)
        self.assertIn("qt6ct", self.metadata["generate-rpm"]["recommends"])
