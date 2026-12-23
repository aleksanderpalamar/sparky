from pathlib import Path
import os
import subprocess
import tempfile
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[1]
STOP = "stop sparky-resources.service"
FAKES = {
    "loginctl": 'echo "1000 ana yes active"\necho "1001 bia no active"\n',
    "systemctl": 'echo "$@" >> "$CALLS"\n',
}


def stopped(command):
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        for name, body in FAKES.items():
            fake = folder / name
            fake.write_text(f"#!/bin/sh\n{body}")
            fake.chmod(0o755)
        calls = folder / "calls"
        env = {**os.environ, "PATH": f"{folder}:{os.environ['PATH']}", "CALLS": str(calls)}
        subprocess.run(command, env=env, check=True)
        return calls.read_text().splitlines() if calls.exists() else []


class ResourcesUpgradeTest(unittest.TestCase):
    def assert_stops_every_session(self, calls):
        self.assertEqual(
            calls,
            [f"--user -M ana@ {STOP}", f"--user -M bia@ {STOP}"],
        )

    def test_deb_para_o_servico_antigo_antes_de_atualizar(self):
        script = ROOT / "packaging/debian/preinst"
        self.assertTrue(os.access(script, os.X_OK))
        self.assert_stops_every_session(stopped(["sh", str(script), "upgrade"]))
        self.assertEqual(stopped(["sh", str(script), "install"]), [])

    def test_rpm_para_o_servico_antigo_antes_de_atualizar(self):
        manifest = tomllib.loads((ROOT / "crates/sparky-compositor/Cargo.toml").read_text())
        rpm = manifest["package"]["metadata"]["generate-rpm"]
        self.assertEqual(rpm["pre_install_script"], "../../packaging/fedora/preinst")
        script = ROOT / "packaging/fedora/preinst"
        self.assert_stops_every_session(stopped(["sh", str(script), "2"]))
        self.assertEqual(stopped(["sh", str(script), "1"]), [])

    def test_arch_para_o_servico_antigo_antes_de_atualizar(self):
        pkgbuild = (ROOT / "packaging/arch/PKGBUILD").read_text()
        package = pkgbuild.split("package_sparky() {", 1)[1].split("\n}", 1)[0]
        self.assertIn("install=sparky.install", package)
        script = ROOT / "packaging/arch/sparky.install"
        self.assert_stops_every_session(
            stopped(["bash", "-c", f'source "{script}" && pre_upgrade 0.40.0-1 0.39.0-1'])
        )


if __name__ == "__main__":
    unittest.main()
