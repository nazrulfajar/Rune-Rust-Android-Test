"""Check the reviewed revision and GitHub Native jobs before merging a PR."""
import argparse
import json
import subprocess

from tasks import folder

REPO = "nazrulfajar/Rune-Rust-Android-Test"
API = f"repos/{REPO}"
REQUIRED = {
    "build (ubuntu-24.04, android, arm64-v8a, aarch64-linux-android)",
    "build (ubuntu-24.04, emulator, x86_64, x86_64-linux-android)",
    "build (windows-2025, windows)", "build (macos-15, ios)",
    "android7 (24)", "android7 (25)",
}


def run(*args):
    return subprocess.check_output(args, text=True, encoding="utf-8").strip()


def api(path):
    return json.loads(run("gh", "api", f"{API}/{path}"))


def require(condition, reason):
    if not condition:
        raise SystemExit(reason)


def check_ci(workflow, jobs, sha, event):
    require(workflow["head_sha"] == sha and workflow["event"] == event
            and workflow["conclusion"] == "success", "Native pending, failed or stale")
    passed = {job["name"] for job in jobs if job["conclusion"] == "success"}
    require(REQUIRED <= passed, f"Missing successful jobs: {REQUIRED - passed}")


def native(sha, event, branch):
    path = f"actions/workflows/native.yml/runs?head_sha={sha}&event={event}"
    runs = api(path)["workflow_runs"]
    workflow = next((r for r in runs if r["head_branch"] == branch), None)
    require(workflow, f"No Native run for {sha}")
    print(workflow["html_url"])
    jobs = api(f"actions/runs/{workflow['id']}/jobs?per_page=100")["jobs"]
    check_ci(workflow, jobs, sha, event)


def check_review(state, review, sha, base):
    require(state and all(i["status"] == "VERIFIED" for i in state.values()),
            "Unverified issues")
    require(review["head"] == sha and review["base"] == base
            and review["verdict"] == "PASS" and review["reviewer"]
            and review["reviewer"] not in review["authors"]
            and review["authors"] and review["evidence"] == "review.md",
            "Missing or stale independent review")


def integrate(args):
    pr = api(f"pulls/{args.pr}")
    if args.action == "main":
        require(pr["merged"], "PR still open")
        native(pr["merge_commit_sha"], "push", "main")
        return
    directory = folder(args.feature)
    sha = run("git", "rev-parse", "HEAD")
    branch = run("git", "branch", "--show-current")
    base = api("commits/main")["sha"]
    require(pr["state"] == "open" and not pr["draft"] and pr["base"]["ref"] == "main"
            and pr["head"]["repo"]["full_name"] == REPO
            and pr["head"]["sha"] == sha and branch == pr["head"]["ref"]
            and branch.endswith("/" + args.feature), "Wrong PR, branch or revision")
    require(not run("git", "status", "--porcelain", "-uno"), "Tracked changes pending")
    require(run("git", "merge-base", sha, base) == base, "Update branch and re-review")
    state = json.loads((directory / "state.json").read_text(encoding="utf-8"))
    review = json.loads((directory / "evidence/review.json").read_text(encoding="utf-8"))
    check_review(state, review, sha, base)
    require((directory / "evidence/review.md").read_text(encoding="utf-8").strip(),
            "Empty review report")
    native(sha, "pull_request", branch)
    subprocess.run(["gh", "pr", "checks", str(args.pr), "-R", REPO], check=True)
    require(api("commits/main")["sha"] == base, "Main advanced")
    if args.action == "merge":
        subprocess.run(["gh", "pr", "merge", str(args.pr), "-R", REPO,
                        "--squash", "--match-head-commit", sha], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=["check", "merge", "main"])
    parser.add_argument("feature")
    parser.add_argument("pr", type=int)
    integrate(parser.parse_args())
