import unittest

from ci.security.approval import LABEL, approved


def event(kind, name, at):
    return {"event": kind, "label": {"name": name}, "created_at": at}


class ApprovalTest(unittest.TestCase):
    PUSHED = "2026-12-10T10:00:00Z"

    def test_label_after_last_push_approves(self):
        self.assertTrue(approved([event("labeled", LABEL, "2026-12-10T11:00:00Z")], self.PUSHED))

    def test_label_before_last_push_does_not_approve(self):
        self.assertFalse(approved([event("labeled", LABEL, "2026-12-10T09:00:00Z")], self.PUSHED))

    def test_removed_label_does_not_approve(self):
        events = [event("labeled", LABEL, "2026-12-10T11:00:00Z"), event("unlabeled", LABEL, "2026-12-10T12:00:00Z")]
        self.assertFalse(approved(events, self.PUSHED))

    def test_other_labels_do_not_approve(self):
        self.assertFalse(approved([event("labeled", "bug", "2026-12-10T11:00:00Z")], self.PUSHED))

    def test_unknown_push_time_does_not_approve(self):
        self.assertFalse(approved([event("labeled", LABEL, "2026-12-10T11:00:00Z")], None))
