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


def check_rules(rules):
    require(any(r["type"] == "pull_request" for r in rules), "PR rule missing")
    for rule in rules:
        if rule["type"] != "required_status_checks":
            continue
        params = rule["parameters"]
        checks = {c["context"] for c in params["required_status_checks"]
                  if c.get("integration_id") == 15368}  # GitHub Actions
        if params["strict_required_status_checks_policy"] and REQUIRED <= checks:
            return
    raise SystemExit("Strict Native checks missing on main")


def check_identity(pr, review, feature):
    require(pr["base"]["repo"]["full_name"] == REPO and pr["base"]["ref"] == "main"
            and pr["head"]["repo"]["full_name"] == REPO
            and pr["number"] == review["pr"] and pr["head"]["sha"] == review["head"]
            and pr["head"]["ref"] == review["branch"]
            and review["branch"].partition("/")[2] == feature, "PR checkpoint mismatch")


def integrate(args):
    directory = folder(args.feature)
    evidence = directory / "evidence"
    require((evidence / "review.json").is_file(), "Missing review checkpoint")
    review = json.loads((evidence / "review.json").read_text(encoding="utf-8"))
    state = json.loads((directory / "state.json").read_text(encoding="utf-8"))
    pr = api(f"pulls/{args.pr}")
    check_identity(pr, review, args.feature)
    require((evidence / "review.md").read_text(encoding="utf-8").strip(),
            "Empty review report")
    if args.action == "main":
        require(pr["merged"], "PR still open")
        commit = api(f"commits/{pr['merge_commit_sha']}")
        check_review(state, review, pr["head"]["sha"], commit["parents"][0]["sha"])
        native(pr["merge_commit_sha"], "push", "main")
        return
    sha = run("git", "rev-parse", "HEAD")
    branch = run("git", "branch", "--show-current")
    base = api("commits/main")["sha"]
    require(pr["state"] == "open" and not pr["draft"]
            and branch == pr["head"]["ref"], "Wrong branch or PR state")
    require(not run("git", "status", "--porcelain", "-uno"), "Tracked changes pending")
    require(run("git", "merge-base", sha, base) == base, "Update branch and re-review")
    check_review(state, review, sha, base)
    native(sha, "pull_request", branch)
    subprocess.run(["gh", "pr", "checks", str(args.pr), "-R", REPO], check=True)
    require(api("commits/main")["sha"] == base, "Main advanced")
    check_rules(api("rules/branches/main"))
    if args.action == "merge":
        subprocess.run(["gh", "pr", "merge", str(args.pr), "-R", REPO,
                        "--squash", "--match-head-commit", sha], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=["check", "merge", "main"])
    parser.add_argument("feature")
    parser.add_argument("pr", type=int)
    integrate(parser.parse_args())
