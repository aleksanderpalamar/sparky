import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


class DefaultIconTheme(unittest.TestCase):
    def test_todo_tema_de_cores_usa_os_icones_sparky(self):
        for theme in sorted((ROOT / "data/themes").iterdir()):
            if not (theme / "colors.toml").is_file():
                continue
            self.assertEqual((theme / "icons.theme").read_text().strip(), "Sparky", theme.name)


if __name__ == "__main__":
    unittest.main()
