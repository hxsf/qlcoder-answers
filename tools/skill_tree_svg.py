"""Draw the archived prerequisite graph. Only the layout step uses Graphviz."""

import json
import math
import subprocess
import unicodedata
from html import escape


STATE_LABEL = {"solved": "已解决", "partial": "分关进行中", "unsolved": "未解决"}
FONT = "Inter, 'PingFang SC', 'Microsoft YaHei', 'Noto Sans CJK SC', sans-serif"
NODE_HEIGHT = 28
BADGE_WIDTH = 33
MARGIN = 22


def node_label(task):
    if task["levels"]:
        return f'{task["title"]} · {task["levels_passed"] or 0}/{task["levels"]}'
    return task["title"]


def node_width(task):
    # Reserve space for each glyph without measuring fonts installed on this machine.
    width = sum(14 if unicodedata.east_asian_width(c) in "WF" else 8 for c in node_label(task))
    return BADGE_WIDTH + width + 15


def graph_layout(tasks, edges):
    if not tasks:
        return {}, [], 0, 0
    root = next((item for item in tasks if item["prerequisites"] == []), tasks[0])
    lines = [
        "digraph {",
        f'graph [root="n{root["id"]}", ranksep=2.5, overlap=prism, sep="+6", splines=true];',
        'node [fixedsize=true, shape=box, label=""];',
        'edge [arrowsize=0.6];',
    ]
    for t in tasks:
        width = node_width(t)
        lines.append(f'n{t["id"]} [width={width / 72:.6f}, height={NODE_HEIGHT / 72:.6f}];')
    lines.extend(f"n{parent} -> n{child};" for parent, child in edges)
    lines.append("}")
    result = subprocess.run(["twopi", "-Tjson"], input="\n".join(lines), text=True,
                            capture_output=True, check=True)
    layout = json.loads(result.stdout)
    left, bottom, right, top = map(float, layout["bb"].split(","))

    def xy(point):
        x, y = map(float, point)
        return x - left, top - y

    nodes = {int(node["name"][1:]): xy(node["pos"].split(",")) for node in layout["objects"]}
    ids = {node["_gvid"]: int(node["name"][1:]) for node in layout["objects"]}
    routes = []
    for edge in layout["edges"]:
        curve = next(op["points"] for op in edge["_draw_"] if op["op"] == "b")
        head = next(op["points"] for op in edge["_hdraw_"] if op["op"] in ("P", "p"))
        routes.append((ids[edge["tail"]], ids[edge["head"]], list(map(xy, curve)),
                       list(map(xy, head))))
    return nodes, routes, right - left, top - bottom


def node_svg(task, x, y):
    number, title, state = task["id"], escape(task["title"]), task["state"]
    width = node_width(task)
    left, top = x - width / 2, y - NODE_HEIGHT / 2
    prerequisites = task["prerequisites"]
    parents = "unknown" if prerequisites is None else ",".join(map(str, prerequisites))
    progress = (f'{task["levels_passed"] or 0}/{task["levels"]}' if task["levels"] else "")
    progress_attr = f' data-progress="{progress}"' if progress else ""
    status = STATE_LABEL[state] + (f"（{progress} 关）" if progress else "")
    label = f'{number:03} {title} · {status} · {escape(task["availability"])}'
    href = escape(task["href"])
    # Use absolute coordinates so an HTML viewer can focus a node with getBBox().
    return (
        f'<a class="task {state}" data-id="{number}" data-title="{title}" '
        f'data-prerequisites="{parents}" data-availability="{escape(task["availability"])}"{progress_attr} '
        f'href="{href}" xlink:href="{href}" '
        f'aria-label="{label}" tabindex="0">\n'
        f'<title>{label}</title>'
        f'<rect class="card" x="{left:.2f}" y="{top:.2f}" width="{width}" height="{NODE_HEIGHT}" rx="7"/>'
        f'<rect class="badge" x="{left + 3:.2f}" y="{top + 3:.2f}" width="{BADGE_WIDTH - 3}" '
        f'height="{NODE_HEIGHT - 6}" rx="4"/>'
        f'<text class="number" text-anchor="middle" x="{left + BADGE_WIDTH / 2 + 1.5:.2f}" y="{y+4:.2f}">'
        f'{number:03}</text>'
        f'<text class="name" x="{left + BADGE_WIDTH + 6:.2f}" y="{y+5:.2f}">'
        f'{escape(node_label(task))}</text></a>'
    )


def render_svg(tasks):
    """Return standalone SVG; task links resolve relative to the SVG in assets/."""
    edges = [(p, t["id"]) for t in tasks for p in (t["prerequisites"] or [])]
    connected = {n for edge in edges for n in edge}
    graph = [t for t in tasks if t["id"] in connected]
    nodes, routes, graph_width, graph_height = graph_layout(graph, edges)
    width = max(780, math.ceil(graph_width) + 2 * MARGIN)
    graph_top = 64
    x_offset = (width - graph_width) / 2
    content = []

    # Graphviz routes around node rectangles. Keep both its spline and its arrowhead.
    for parent, child, curve, head in routes:
        def points(coords):
            return " ".join(f"{x + x_offset:.2f},{y + graph_top:.2f}" for x, y in coords)

        path = f"M{points(curve[:1])} C{points(curve[1:])}"
        content.append(f'<g class="edge" data-from="{parent}" data-to="{child}">'
                       f'<path d="{path}"/><polygon points="{points(head)}"/></g>')
    for t in graph:
        x, y = nodes[t["id"]]
        content.append(node_svg(t, x + x_offset, y + graph_top))

    y = graph_top + graph_height + MARGIN
    groups = [
        ("独立题目", [t for t in tasks if t["id"] not in connected and t["prerequisites"] == []]),
        ("前置关系未知", [t for t in tasks if t["id"] not in connected and t["prerequisites"] is None]),
    ]
    for heading, items in groups:
        if not items:
            continue
        content.append(f'<path class="rule" d="M{MARGIN} {y:.2f}H{width - MARGIN}"/>')
        content.append(f'<text class="section" x="{MARGIN}" y="{y + 23:.2f}">{heading} · {len(items)}</text>')
        x = MARGIN
        y += 47
        for t in items:
            w = node_width(t)
            if x > MARGIN and x + w > width - MARGIN:
                x, y = MARGIN, y + NODE_HEIGHT + 8
            content.append(node_svg(t, x + w / 2, y))
            x += w + 10
        y += NODE_HEIGHT / 2 + MARGIN

    height = math.ceil(y)
    header = [
        '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
        f'id="skill-tree" width="{width}" height="{height}" viewBox="0 0 {width} {height}" '
        'role="group" aria-labelledby="tree-title tree-description">',
        '<title id="tree-title">千里码题目技能树</title>',
        f'<desc id="tree-description">{len(tasks)} 道题，{len(edges)} 条已知前置关系。箭头从前置题指向后续题。'
        '查看节点可读取完整题名与解题状态，打开节点可查看题目的 README。</desc>',
        f'<style>\n#skill-tree text {{font-family:{FONT}}}',
        '#skill-tree .rule {stroke:#cbd5dc; fill:none}',
        '#skill-tree .edge {color:#778b98}',
        '#skill-tree .edge path {stroke:currentColor; stroke-width:1.6; fill:none}',
        '#skill-tree .edge polygon {stroke:currentColor; stroke-width:.55; fill:currentColor}',
        '#skill-tree a {text-decoration:none}',
        '#skill-tree .card {stroke:#a8b5bf; stroke-width:1.4; fill:#fff}',
        '#skill-tree .badge {fill:#e9eff3}',
        '#skill-tree .number {font:600 11px ui-monospace, Menlo, Consolas, monospace; fill:#354753}',
        '#skill-tree .name {font-size:13.5px; font-weight:550; fill:#20323c}',
        '#skill-tree .solved .card {fill:#f0faf6; stroke:#77a997}',
        '#skill-tree .solved .badge {fill:#206855}',
        '#skill-tree .solved .number, #skill-tree .partial .number {fill:#fff}',
        '#skill-tree .partial .card {fill:#fff6e7; stroke:#aa671c; stroke-dasharray:4 2}',
        '#skill-tree .partial .badge {fill:#965713}',
        '#skill-tree .section {font-size:15px; font-weight:650; fill:#445765}',
        '#skill-tree .heading {font-size:22px; font-weight:700; fill:#20323c}',
        '#skill-tree .task:focus .card, #skill-tree .task:hover .card {stroke:#214d7a; stroke-width:2.6}',
        '</style>',
        f'<rect width="{width}" height="{height}" rx="10" fill="#fbfcfd"/>',
        f'<text class="heading" x="{MARGIN}" y="35">题目前置关系</text>',
    ]
    x = width - 327
    for state, label in STATE_LABEL.items():
        header.append(f'<g class="{state}"><rect class="card" x="{x}" y="21" width="18" height="14" rx="4"/>'
                      f'<rect class="badge" x="{x+3}" y="24" width="8" height="8" rx="2"/>'
                      f'<text class="section" x="{x+25}" y="34">{label}</text></g>')
        x += 122 if state == "partial" else 93
    header.append(f'<path class="rule" d="M{MARGIN} 49H{width - MARGIN}"/>')
    return "\n".join([*header, *content, "</svg>", ""])
