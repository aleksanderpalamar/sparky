from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
ARCHIVES = [
    "application/x-compressed-tar",
    "application/x-bzip2-compressed-tar",
    "application/x-bzip-compressed-tar",
    "application/x-xz-compressed-tar",
    "application/x-zstd-compressed-tar",
    "application/x-lz4-compressed-tar",
    "application/x-tar",
    "application/zip",
    "application/x-7z-compressed",
    "application/vnd.rar",
]


class FilesArchivesTest(unittest.TestCase):
    def test_atalho_do_sparky_files_aceita_compactados(self):
        desktop = (ROOT / "data/applications/sparky-files.desktop").read_text()
        line = next(line for line in desktop.splitlines() if line.startswith("MimeType="))
        declared = line.removeprefix("MimeType=").split(";")
        for mime in ARCHIVES:
            self.assertIn(mime, declared)

    def test_sparky_abre_compactados_no_sparky_files(self):
        defaults = (ROOT / "data/applications/sparky-mimeapps.list").read_text()
        for mime in ARCHIVES:
            self.assertIn(f"{mime}=sparky-files.desktop", defaults.splitlines())


if __name__ == "__main__":
    unittest.main()
