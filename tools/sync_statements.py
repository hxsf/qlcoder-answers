"""从千里码公开题页核对 README 题面。默认只读，--write 写入，--cache-dir 使用离线 HTML。

依赖：beautifulsoup4、markdownify==1.2.4、PyYAML。退出码 0 表示一致，1 表示有差异，2 表示采集或校验失败。
"""

import argparse
from collections import Counter
from html import escape
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import NamedTemporaryFile
import unicodedata
from urllib.parse import quote, urljoin, urlsplit

from bs4 import BeautifulSoup
from markdownify import MarkdownConverter
import yaml


ROOT = Path(__file__).resolve().parents[1]
SITE = "https://qlcoder.app/"
STATEMENT = "\n## 题面\n"
# These two level-two headings are part of the original contest statements.
CONTEST_HEADINGS = {"## 赛码会简介", "## 赛题介绍"}


def page_html(cache_dir, number, url):
    if cache_dir is not None:
        return (cache_dir / f"{number:03}.html").read_text(encoding="utf-8")
    result = subprocess.run([
        "curl", "--disable", "--silent", "--show-error", "--fail", "--proto", "=https",
        "--max-time", "20", "--retry", "2", "--retry-max-time", "45",
        "--write-out", "\\n%{http_code} %{content_type}", url,
    ], capture_output=True)
    if result.returncode:
        raise ValueError(result.stderr.decode("utf-8", errors="replace").strip())
    raw, _, status = result.stdout.rpartition(b"\n")
    if status.split(b";", 1)[0].lower() != b"200 text/html":
        raise ValueError(f"题页响应异常 HTTP {status.decode(errors='replace')}")
    return raw.decode("utf-8")


class StatementMarkdown(MarkdownConverter):
    def convert_hN(self, n, el, text, parent_tags):
        return super().convert_hN(min(6, n + self.options["heading_shift"]), el, text, parent_tags)

    def convert_pre(self, el, text, parent_tags):
        raw = el.get_text().replace("\r\n", "\n").strip("\n")
        fence = "`" * (1 + max([2] + [len(run) for run in re.findall(r"`+", raw)]))
        return f"\n\n{fence}\n{raw}\n{fence}\n\n"

    def escape(self, text, parent_tags):
        # Only escape source text, never generated Markdown or a code span.
        # Before ordinary letters (e.g. \id) a backslash is already literal.
        text = re.sub(r"\\+(?=[^\w\s]|$)|\\{2,}", lambda m: 2 * m[0], text)
        text = text.replace("`", r"\`")
        text = re.sub(r"^([ \t]*)(-{3,})([ \t]*)$", r"\1\\\2\3", text, flags=re.M)
        text = re.sub(r"\$([^\n$]+)\$", r"&#36;\1&#36;", text)
        text = re.sub(r"<(?=/?[A-Za-z][^<>\n]*>|!)", "&lt;", text)
        return super().escape(text, parent_tags)

    def convert_strong(self, el, text, parent_tags):
        if not text:
            return ""
        # A Markdown delimiter beside punctuation and a CJK letter can become
        # literal asterisks. Keep the emphasis as inline HTML at these boundaries.
        first, last = text[0], text[-1]
        prev = str(el.previous_sibling or "")[-1:]
        after = str(el.next_sibling or "")[:1]
        def punctuation(char):
            return char and (unicodedata.category(char)[0] in "PS")
        if ((punctuation(first) and prev and not (prev.isspace() or punctuation(prev)))
                or (punctuation(last) and after and not (after.isspace() or punctuation(after)))
                or el.get_text(strip=True) in {"0", "1", "容"}):
            return f"<strong>{text}</strong>"
        return super().convert_strong(el, text, parent_tags)

    convert_b = convert_strong

    def convert_i(self, el, text, parent_tags):
        if "iconfont" in el.get("class", []) and el.get("title"):
            return f'<span title="{escape(el["title"], quote=True)}">{text}</span>'
        return super().convert_i(el, text, parent_tags)

    def convert_sup(self, el, text, parent_tags):
        return f"<sup>{text}</sup>"

    def convert_sub(self, el, text, parent_tags):
        return f"<sub>{text}</sub>"


def local_target(raw, url, folder, tasks, resources):
    if raw.startswith("#"):
        return raw
    absolute = urljoin(url, raw)
    parsed = urlsplit(absolute)
    if parsed.scheme not in {"http", "https", "mailto"}:
        raise ValueError(f"不支持的题面链接协议 {parsed.scheme}")
    if parsed.hostname in {"qlcoder.app", "qlcoder.com", "www.qlcoder.com"}:
        task = re.fullmatch(r"/task/([0-9a-f]+)/?", parsed.path)
        if task and task[1] in tasks and not parsed.query:
            relative = os.path.relpath(tasks[task[1]], folder)
            return quote(relative) + ("#" + parsed.fragment if parsed.fragment else "")
    row = resources.get(absolute)
    if row and row["status"] == "ok":
        for path in row["paths"]:
            asset = ROOT / path
            if asset.is_relative_to(folder / "question") and asset.is_file():
                return quote(asset.relative_to(folder).as_posix())
    return absolute


def converted(section, resolve):
    # Page HTML contains notification and layout widgets outside these sections.
    for tag in section.select("script,style,iframe,form,input,button,textarea,noscript"):
        tag.decompose()
    for tag in section.select("font,span"):
        if tag.name == "font" and tag.get("color", "").lower() == "red":
            tag.name = "strong"
            tag.attrs = {}
        else:
            tag.unwrap()
    for link in section.select("a[href],img[src]"):
        key = "src" if link.name == "img" else "href"
        if link.get("data-cfemail"):
            # Match the public browser-rendered text of Cloudflare email links.
            encoded = bytes.fromhex(link["data-cfemail"])
            link.replace_with(bytes(byte ^ encoded[0] for byte in encoded[1:]).decode("utf-8"))
        else:
            link[key] = resolve(link[key].strip())
            if link.name == "img":
                link["alt"] = link.get("alt") or "题图"
            elif not link.get_text(strip=True) and not link.find("img"):
                link.string = Path(urlsplit(link[key]).path).name or link[key]

    lines = []
    fence = None
    depths = [int(tag.name[1]) for tag in section.find_all(re.compile(r"^h[1-6]$"))]
    # The original headings belong beneath the README's level-two 题面 heading.
    md = StatementMarkdown(heading_style="ATX", bullets="-", escape_misc=False,
                           escape_underscores=False, table_infer_header=True,
                           heading_shift=max(0, 3 - min(depths, default=3)))
    for line in md.convert_soup(section).strip().splitlines():
        if fence or re.fullmatch(r"`{3,}", line):
            lines.append(line)
            if line == fence:
                fence = None
            elif fence is None:
                fence = line
        elif line.strip():
            lines.append(line.rstrip() + ("\\" if line.endswith("  ") else ""))
        elif lines and lines[-1]:
            lines.append("")
    return "\n".join(lines).strip()


def extract_statement(raw, title, resolve):
    soup = BeautifulSoup(raw, "html.parser")
    headings = soup.select(".col-lg-8 > h1")
    leads = soup.select(".col-lg-8 > p.lead")
    if len(headings) != 1 or len(leads) != 1:
        raise ValueError("没有找到唯一的题名和题面")
    for score in headings[0].select("small"):
        score.decompose()
    actual = headings[0].get_text(strip=True)
    if actual != title:
        raise ValueError(f"页面题名 {actual!r} 与目录题名 {title!r} 不一致")
    body = converted(leads[0], resolve)
    if not body:
        raise ValueError("网页题面为空")
    plain = leads[0].get_text(" ", strip=True)
    if re.fullmatch(r"(?:请先?\s*登录(?:后(?:查看|访问)(?:题目|题面|本页)?)?|"
                    r"(?:404\s*)?(?:页面不存在|题目不存在|Not Found))\s*[。！!.]?", plain, re.I):
        raise ValueError("页面只包含访问提示")
    parts = [body]
    for alert in soup.select(".col-lg-8 > .alert"):
        parts.append(converted(alert, resolve))
    for panel in soup.select(".col-md-4 .well"):
        heading = panel.find("h4")
        if heading and re.search(r"奖励规则|背景声", heading.get_text(strip=True)):
            parts.append(converted(panel, resolve))
    for media in soup.select(".col-md-4 video source[src],.col-md-4 audio source[src]"):
        parts.append(f"[题页配音]({resolve(media['src'])})")
    return "\n\n".join(part for part in parts if part)


def after_statement(text):
    """Find the first local section, skipping headings inside example code."""
    pos = 0
    fence = ""
    for line in text.splitlines(keepends=True):
        stripped = line.rstrip("\r\n")
        marker = re.match(r"^ {0,3}(`{3,}|~{3,})", stripped)
        if fence:
            if re.fullmatch(r" {0,3}" + fence[0] + "{" + str(len(fence)) + r",}\s*", stripped):
                fence = ""
        elif marker:
            fence = marker[1]
        elif ((stripped.startswith("## ") and stripped not in CONTEST_HEADINGS)
              or stripped == "### 资源存档说明"
              or stripped == "<!-- 题面结束 -->"
              or stripped.startswith("两张表格原样收录，作者 Ken10311120，")):
            break
        pos += len(line)
    return text[pos:]


def read_document(path):
    text = path.read_text(encoding="utf-8")
    if not text.startswith("---\n") or "\n---\n" not in text[4:]:
        raise ValueError("缺少 YAML front matter")
    front, body = text[4:].split("\n---\n", 1)
    meta = yaml.safe_load(front)
    number, hexid, title = path.parent.name.split("-", 2)
    url = SITE + "task/" + hexid
    if (meta["id"], str(meta["hexid"]), meta["source"]) != (int(number), hexid, url):
        raise ValueError("目录与题目元数据不符")
    if meta["availability"] != "历史题面" and meta["title"] != title:
        raise ValueError("题名与目录名不符")
    if not re.fullmatch(r"[a-f0-9]+", hexid):
        raise ValueError("hexid 格式不正确")
    if body.count(STATEMENT) != 1:
        raise ValueError("README 需要唯一的题面标题")
    prefix, body = body.split(STATEMENT)
    return text, front, meta, prefix, body


def updated_document(front, prefix, body, statement):
    front, count = re.subn(r"(?m)^statement_source: .+$", "statement_source: 现站题面", front)
    if count != 1:
        raise ValueError("缺少唯一的题面来源字段")
    tail = after_statement(body)
    return "---\n" + front + "\n---\n" + prefix + STATEMENT + "\n" + statement + "\n" + (
        "\n" + tail if tail else "")


def save(path, content, original):
    f = NamedTemporaryFile(mode="w", dir=path.parent, encoding="utf-8", delete=False)
    tmp = Path(f.name)
    try:
        with f:
            f.write(content)
        tmp.chmod(path.stat().st_mode)
        if path.read_text(encoding="utf-8") != original:
            raise ValueError("README 在同步期间有外部改动")
        os.replace(tmp, path)
    finally:
        tmp.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ids", nargs="*", type=int, metavar="ID")
    parser.add_argument("--write", action="store_true", help="将核对后的现站原文写入 README")
    parser.add_argument("--cache-dir", type=Path, help="只读取指定目录的三位题号.html 文件")
    args = parser.parse_args()
    paths = {int(p.parent.name.split("-", 1)[0]): p for p in ROOT.glob("[0-9]*-*/README.md")}
    unknown = set(args.ids) - paths.keys()
    if unknown:
        parser.error(f"仓库内没有题号 {sorted(unknown)}")
    tasks = {p.parent.name.split("-", 2)[1]: p for p in paths.values()}
    rows = json.loads((ROOT / "assets/resources.json").read_text(encoding="utf-8"))["resources"]
    resources = {row["url"]: row for row in rows}
    counts = Counter()
    for number in sorted(set(args.ids) or paths):
        path = paths[number]
        try:
            original, front, meta, prefix, body = read_document(path)
            if meta["availability"] == "历史题面":
                result = "历史题面"
            else:
                url = meta["source"]
                def resolve(raw):
                    return local_target(raw, url, path.parent, tasks, resources)
                statement = extract_statement(page_html(args.cache_dir, number, url), meta["title"], resolve)
                content = updated_document(front, prefix, body, statement)
                if content == original:
                    result = "一致"
                elif args.write:
                    save(path, content, original)
                    result = "已更新"
                else:
                    result = "有差异"
        except (OSError, ValueError, KeyError, yaml.YAMLError) as exc:
            print(f"{number:03} 失败：{exc}", file=sys.stderr)
            counts["失败"] += 1
            continue
        counts[result] += 1
        if args.ids or result != "一致":
            print(f"{number:03} {result}")
    print("，".join(f"{key} {value}" for key, value in counts.items()))
    return 2 if counts["失败"] else int(bool(counts["有差异"]))


if __name__ == "__main__":
    sys.exit(main())
