from collections import Counter
from pathlib import Path

text = (Path(__file__).parent / "question" / "santi.txt").read_text(encoding="utf-8")
letters = Counter(text)
pairs = Counter(a + b for a, b in zip(text, text[1:])
                if "\u4e00" <= a <= "\u9fff" and "\u4e00" <= b <= "\u9fff")
# 文本长度对每个候选词相同，排序时可约去。
eligible = (word for word, count in pairs.items() if count > 100)
best = max(eligible, key=lambda word: pairs[word] / (letters[word[0]] * letters[word[1]]))
print(best)
