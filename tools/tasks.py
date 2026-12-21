"""Local checkpoints for a single writer. Run from the repository root."""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(".scratch")
SLUG = r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*"


def folder(feature):
    if not re.fullmatch(SLUG, feature):
        raise ValueError("expected a lowercase feature slug")
    return ROOT / feature


def save(path, state):
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(state, indent=2) + "\n", encoding="utf-8")
    tmp.replace(path)


def start(feature, titles):
    directory = folder(feature)
    directory.mkdir(parents=True, exist_ok=False)
    (directory / "issue").mkdir()
    (directory / "evidence").mkdir()
    (directory / "spec.md").write_text(
        f"# {feature}\n\n## Objective and reference\n\n## Boundaries and dependencies\n"
        "\n## Acceptance criteria and test plan\n\n## Performance budget\n",
        encoding="utf-8",
    )
    state = {}
    for number, title in enumerate(titles, 1):
        (directory / "issue" / f"{number}.md").write_text(
            f"# {number}. {title}\n\n## Scope and dependencies\n\n## Acceptance criteria\n"
            "\n## Tests and benchmarks\n\n## Findings and fixes\n",
            encoding="utf-8",
        )
        state[str(number)] = {"status": "READY", "attempts": 0}
    save(directory / "state.json", state)


def transition(item, action, evidence):
    if not evidence.strip():
        raise ValueError("supply a checkpoint or evidence reference")
    if action == "begin" and item["status"] in ("READY", "REWORK"):
        item["attempts"] += 1
        item["status"] = "ACTIVE"
    elif action == "block" and item["status"] != "VERIFIED":
        item["status"] = "BLOCKED"
    elif action == "unblock" and item["status"] == "BLOCKED":
        item.update(status="READY", attempts=0, failures=[])
    elif action == "retry" and item["status"] in ("ACTIVE", "VERIFIED"):
        failures = item.setdefault("failures", [])
        failures.append(evidence)
        exhausted = item["attempts"] >= 5 or failures.count(evidence) >= 3
        item["status"] = "BLOCKED" if exhausted else "REWORK"
    elif action == "verify" and item["status"] == "ACTIVE":
        item["status"] = "VERIFIED"
    else:
        raise ValueError(f"invalid transition: {item['status']} -> {action}")
    item.setdefault("history", []).append([action, evidence])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("feature")
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("init").add_argument("titles", nargs="+")
    actions.add_parser("status")
    for action in ("begin", "retry", "block", "unblock", "verify"):
        command = actions.add_parser(action)
        command.add_argument("issue")
        command.add_argument("evidence")
    args = parser.parse_args()
    path = folder(args.feature) / "state.json"
    if args.action == "init":
        start(args.feature, args.titles)
    state = json.loads(path.read_text(encoding="utf-8"))
    if args.action not in ("init", "status"):
        transition(state[args.issue], args.action, args.evidence)
        save(path, state)
    print(json.dumps(state, indent=2))


if __name__ == "__main__":
    main()
