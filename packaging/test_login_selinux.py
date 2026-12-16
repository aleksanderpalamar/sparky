from pathlib import Path
import os
import subprocess
import tempfile
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[1]
POLICY = "packaging/fedora/sparky-login.cil"
INSTALLED = "/usr/share/selinux/packages/sparky-login.cil"
COMMANDS = ["systemd-sysusers", "systemd-tmpfiles", "systemctl", "semodule", "selinuxenabled", "load_policy", "restorecon"]


def run(script, argument, failing=()):
    with tempfile.TemporaryDirectory() as folder:
        log = Path(folder) / "log"
        log.touch()
        for command in COMMANDS:
            fake = Path(folder) / command
            status = 1 if command in failing else 0
            fake.write_text(f'#!/bin/sh\necho "{command} $*" >> "{log}"\nexit {status}\n')
            fake.chmod(0o755)
        shell = ["/bin/sh", str(ROOT / "packaging/fedora" / script), argument]
        result = subprocess.run(shell, env={**os.environ, "PATH": folder}, check=False)
        return result.returncode, log.read_text().splitlines()


class LoginSelinuxTest(unittest.TestCase):
    def setUp(self):
        manifest = ROOT / "crates/sparky-compositor/Cargo.toml"
        self.rpm = tomllib.loads(manifest.read_text())["package"]["metadata"]["generate-rpm"]

    def test_a_regra_marca_so_o_servico_de_login_como_gerenciador_de_login(self):
        rule = '(filecon "/usr/bin/sparky-login" file (system_u object_r xdm_exec_t ((s0) (s0))))'
        self.assertEqual((ROOT / POLICY).read_text().splitlines(), [rule])

    def test_rpm_leva_a_regra_e_os_scripts(self):
        assets = {asset["source"]: asset["dest"] for asset in self.rpm["assets"]}
        self.assertEqual(assets.get(f"../../{POLICY}"), INSTALLED)
        self.assertEqual(self.rpm["post_install_script"], "../../packaging/fedora/postinst")
        self.assertEqual(self.rpm["post_uninstall_script"], "../../packaging/fedora/postrm")

    def test_os_papeis_de_parede_nao_mexem_na_regra_do_login(self):
        variant = self.rpm["variants"]["wallpapers"]
        self.assertEqual(variant.get("post_install_script"), ":")
        self.assertEqual(variant.get("post_uninstall_script"), ":")

    def test_instalar_aplica_a_regra_e_remarca_o_programa(self):
        status, calls = run("postinst", "1")
        self.assertEqual(status, 0)
        expected = [f"semodule -n -i {INSTALLED}", "selinuxenabled ", "load_policy ", "restorecon /usr/bin/sparky-login"]
        self.assertEqual(calls[-4:], expected)

    def test_sem_selinux_ativo_a_instalacao_segue(self):
        status, calls = run("postinst", "1", failing=["selinuxenabled", "semodule"])
        self.assertEqual(status, 0)
        self.assertFalse([call for call in calls if call.startswith(("load_policy", "restorecon"))])

    def test_atualizar_mantem_a_regra_e_remover_o_pacote_a_retira(self):
        self.assertEqual(run("postrm", "1"), (0, []))
        status, calls = run("postrm", "0")
        self.assertEqual(status, 0)
        self.assertEqual(calls, ["semodule -n -r sparky-login", "selinuxenabled ", "load_policy "])


if __name__ == "__main__":
    unittest.main()
