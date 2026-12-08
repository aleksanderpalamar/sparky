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


if __name__ == "__main__":
    unittest.main()
