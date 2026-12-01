"""Build the README preview and the offline skill tree from topic front matter."""

from pathlib import Path
from urllib.parse import quote

import yaml

from skill_tree_svg import render_svg


ROOT = Path(__file__).resolve().parents[1]
PLACEHOLDER = "<!-- SKILL_TREE_SVG -->"


def read_tasks():
    tasks = {}
    for path in ROOT.glob("[0-9]*-*/README.md"):
        with path.open(encoding="utf-8") as source:
            if source.readline().strip() != "---":
                raise ValueError(f"{path}: missing YAML front matter")
            lines = []
            for line in source:
                if line.rstrip() == "---":
                    break
                lines.append(line)
            else:
                raise ValueError(f"{path}: unterminated YAML front matter")
        meta = yaml.safe_load("".join(lines))
        task_id = meta["id"]
        if task_id != int(path.parent.name.split("-", 1)[0]) or task_id in tasks:
            raise ValueError(f"{path}: incorrect or duplicate topic ID {task_id}")

        state = {"已解决": "solved", "未解决": "unsolved"}[meta["solution_status"]]
        passed = meta.get("levels_passed")
        if state == "unsolved" and passed:
            state = "partial"
        tasks[task_id] = {
            "id": task_id,
            "title": meta["title"],
            "prerequisites": meta["prerequisites"],
            "availability": meta["availability"],
            "levels": meta.get("levels"),
            "levels_passed": passed,
            "state": state,
            "href": "../" + quote(path.relative_to(ROOT).as_posix()),
        }

    if not tasks:
        raise ValueError("No topic README files found")
    for task in tasks.values():
        for parent in task["prerequisites"] or []:
            if parent not in tasks:
                raise ValueError(f"Topic {task['id']} references missing prerequisite {parent}")
    return [tasks[n] for n in sorted(tasks)]


def main():
    tasks = read_tasks()
    svg = render_svg(tasks).rstrip()
    template = Path(__file__).with_name("skill-tree.template.html").read_text(encoding="utf-8")
    if template.count(PLACEHOLDER) != 1:
        raise ValueError("Expected one SVG placeholder in the HTML template")
    assets = ROOT / "assets"
    (assets / "skill-tree.svg").write_text(svg + "\n", encoding="utf-8")
    (assets / "skill-tree.html").write_text(template.replace(PLACEHOLDER, svg), encoding="utf-8")


if __name__ == "__main__":
    main()
