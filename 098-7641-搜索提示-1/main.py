from pathlib import Path

from pypinyin import Style, lazy_pinyin, load_phrases_dict

# 影视作品标题中的“传”在这两处读 zhuan。
load_phrases_dict({
    "莫扎特传": [["mò"], ["zhā"], ["tè"], ["zhuàn"]],
    "女医明妃传": [["nǚ"], ["yī"], ["míng"], ["fēi"], ["zhuàn"]],
})
source = Path(__file__).parent / "question/145630854135681.txt"
terms = source.read_text(encoding="utf-8").splitlines()
print("-".join("".join(lazy_pinyin(term, style=Style.NORMAL)) for term in terms))
