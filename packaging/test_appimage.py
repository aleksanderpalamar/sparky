from pathlib import Path
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[1]


def metadata():
    source = (ROOT / "crates/sparky-compositor/Cargo.toml").read_text()
    return tomllib.loads(source)["package"]["metadata"]


class AppImageDependenciesTest(unittest.TestCase):
    def test_arch_sugere_fuse2_para_executar_appimages(self):
        source = (ROOT / "packaging/arch/PKGBUILD").read_text()
        self.assertIn("'fuse2:", source)

    def test_deb_recomenda_a_biblioteca_fuse2(self):
        self.assertIn("libfuse2t64 | libfuse2", metadata()["deb"]["recommends"])

    def test_rpm_recomenda_a_biblioteca_fuse2(self):
        self.assertIn("fuse-libs", metadata()["generate-rpm"]["recommends"])


if __name__ == "__main__":
    unittest.main()
