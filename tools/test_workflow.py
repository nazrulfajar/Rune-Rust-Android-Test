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

    def test_resume_checks_identity(self):
        repo = dict(full_name=integrate.REPO)
        pr = dict(number=42, head=dict(repo=repo, ref="feat/audio", sha="h"),
                  base=dict(repo=repo, ref="main"))
        review = dict(pr=42, branch="feat/audio", head="h")
        integrate.check_identity(pr, review, "audio")
        for change in (dict(pr=43), dict(branch="fix/audio"), dict(head="old")):
            with self.assertRaises(SystemExit):
                integrate.check_identity(pr, review | change, "audio")
        with self.assertRaises(SystemExit):
            integrate.check_identity(pr, review, "other")

    def test_strict_protection(self):
        checks = [dict(context=n, integration_id=15368) for n in integrate.REQUIRED]
        params = dict(strict_required_status_checks_policy=True, required_status_checks=checks)
        rules = [dict(type="pull_request"), dict(type="required_status_checks", parameters=params)]
        integrate.check_rules(rules)
        with self.assertRaises(SystemExit):
            integrate.check_rules(rules[1:])
        params["strict_required_status_checks_policy"] = False
        with self.assertRaises(SystemExit):
            integrate.check_rules(rules)

    def test_ci(self):
        run = dict(head_sha="h", event="pull_request", conclusion="success")
        jobs = [dict(name=n, conclusion="success") for n in integrate.REQUIRED]
        integrate.check_ci(run, jobs, "h", "pull_request")
        for revision, event, results in (("old", "pull_request", jobs),
                                         ("h", "push", jobs),
                                         ("h", "pull_request", jobs[1:])):
            with self.assertRaises(SystemExit):
                integrate.check_ci(run, results, revision, event)
