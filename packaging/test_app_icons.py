import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
TEMPLATES = ROOT / "crates/sparky-icons/templates/apps"


class NativeAppIcons(unittest.TestCase):
    def test_cada_app_nativo_usa_o_icone_sparky_com_o_nome_do_programa(self):
        for desktop in sorted((ROOT / "data/applications").glob("sparky-*.desktop")):
            icons = [line for line in desktop.read_text().splitlines() if line.startswith("Icon=")]
            self.assertEqual(icons, [f"Icon={desktop.stem}"], desktop.name)

    def test_todo_icone_citado_tem_o_modelo_no_sparky_icons(self):
        for desktop in sorted((ROOT / "data/applications").glob("sparky-*.desktop")):
            self.assertTrue((TEMPLATES / f"{desktop.stem}.svg").is_file(), desktop.name)


class SystemAppIcons(unittest.TestCase):
    def test_o_pkgbuild_instala_os_icones_de_app_no_hicolor_do_sistema(self):
        pkgbuild = (ROOT / "packaging/arch/PKGBUILD").read_text()
        self.assertIn(
            "install -Dm644 data/icons/hicolor/scalable/apps/*.svg -t \"$pkgdir/usr/share/icons/hicolor/scalable/apps\"",
            pkgbuild,
        )

    def test_deb_e_rpm_levam_os_icones_de_app_para_o_hicolor_do_sistema(self):
        manifest = (ROOT / "crates/sparky-compositor/Cargo.toml").read_text()
        self.assertIn(
            '["../../data/icons/hicolor/scalable/apps/*", "usr/share/icons/hicolor/scalable/apps/", "644"]',
            manifest,
        )
        self.assertIn(
            '{ source = "../../data/icons/hicolor/scalable/apps/*", dest = "/usr/share/icons/hicolor/scalable/apps/", mode = "644" }',
            manifest,
        )


if __name__ == "__main__":
    unittest.main()
