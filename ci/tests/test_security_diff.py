import unittest

from ci.security.diff import Line, parse_added


DIFF = """diff --git a/src/a.rs b/src/a.rs
--- a/src/a.rs
+++ b/src/a.rs
@@ -3,0 +4,2 @@ fn x() {
+let a = 1;
+let b = 2;
@@ -10 +12 @@
-old
+new
diff --git a/gone.rs b/gone.rs
--- a/gone.rs
+++ /dev/null
@@ -1 +0,0 @@
-removed
diff --git a/novo.sh b/novo.sh
new file mode 100644
--- /dev/null
+++ b/novo.sh
@@ -0,0 +1 @@
+++counter
"""


class AddedLinesTest(unittest.TestCase):
    def test_collects_only_added_lines_with_numbers(self):
        self.assertEqual(parse_added(DIFF), [
            Line("src/a.rs", 4, "let a = 1;"),
            Line("src/a.rs", 5, "let b = 2;"),
            Line("src/a.rs", 12, "new"),
            Line("novo.sh", 1, "++counter"),
        ])

    def test_quoted_non_ascii_paths_are_decoded(self):
        diff = 'diff --git "a/a\\303\\247\\303\\243o.rs" "b/a\\303\\247\\303\\243o.rs"\n' \
               '--- /dev/null\n+++ "b/a\\303\\247\\303\\243o.rs"\n@@ -0,0 +1 @@\n+Command::new("ls");\n'
        self.assertEqual(parse_added(diff), [Line("ação.rs", 1, 'Command::new("ls");')])

    def test_empty_diff_has_no_lines(self):
        self.assertEqual(parse_added(""), [])
