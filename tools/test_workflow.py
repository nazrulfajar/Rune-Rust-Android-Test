import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import integrate
import tasks


class Workflow(unittest.TestCase):
    def test_files_and_no_overwrite(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(tasks, "ROOT", Path(temp)):
            tasks.start("audio-focus", ["Play", "Pause"])
            root = Path(temp, "audio-focus")
            for name in ("spec.md", "issue/1.md", "issue/2.md"):
                self.assertTrue((root / name).is_file())
            self.assertEqual(len(json.loads((root / "state.json").read_text())), 2)
            with self.assertRaises(FileExistsError):
                tasks.start("audio-focus", ["Replacement"])
            with self.assertRaises(ValueError):
                tasks.folder("../outside")

    def test_retry_limits(self):
        for failures in (["x"] * 3, list("abcde")):
            item = dict(status="READY", attempts=0)
            for reason in failures:
                tasks.transition(item, "begin", "scope")
                tasks.transition(item, "retry", reason)
            self.assertEqual(item["status"], "BLOCKED")
            with self.assertRaises(ValueError):
                tasks.transition(item, "verify", "skip")

    def test_review(self):
        review = dict(head="h", base="b", authors=["a"], reviewer="r",
                      verdict="PASS", evidence="review.md")
        state = {"1": {"status": "VERIFIED"}}
        integrate.check_review(state, review, "h", "b")
        for change in (dict(head="old"), dict(base="old"), dict(reviewer="a"),
                       dict(verdict="REWORK"), dict(evidence="")):
            with self.assertRaises(SystemExit):
                integrate.check_review(state, review | change, "h", "b")
        with self.assertRaises(SystemExit):
            integrate.check_review({}, review, "h", "b")

    def test_ci(self):
        run = dict(head_sha="h", event="pull_request", conclusion="success")
        jobs = [dict(name=n, conclusion="success") for n in integrate.REQUIRED]
        integrate.check_ci(run, jobs, "h", "pull_request")
        for revision, event, results in (("old", "pull_request", jobs),
                                         ("h", "push", jobs),
                                         ("h", "pull_request", jobs[1:])):
            with self.assertRaises(SystemExit):
                integrate.check_ci(run, results, revision, event)
