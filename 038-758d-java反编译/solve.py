"""对题目 class 的虚方法调用做记忆化，保留原始 JVM 运算语义。"""
import os
from pathlib import Path
import re
import subprocess
import tempfile

classpath = Path(__file__).resolve().parent / "question"
listing = subprocess.check_output(["javap", "-p", "-classpath", classpath, "Branches"], text=True)
methods = re.findall(r"^  long (\w+)\(long\);$", listing, re.MULTILINE)

with tempfile.TemporaryDirectory() as tmp:
    source = Path(tmp, "CachedBranches.java")
    with source.open("w") as out:
        out.write("""import java.util.HashMap;
class CachedBranches extends Branches {
    record Key(int method, long value) {}
    final HashMap<Key, Long> memo = new HashMap<>();
    public static void main(String[] args) {
        System.out.println(new CachedBranches().vq(390));
    }
""")
        for index, name in enumerate(methods):
            # The JVM permits these Java keywords as method names. Inherit their original bodies.
            if name in {"byte", "case", "char", "do", "else", "for", "goto",
                        "if", "int", "long", "new", "try", "void"}:
                continue
            out.write(f"""
    @Override long {name}(long value) {{
        Key key = new Key({index}, value);
        Long result = memo.get(key);
        if (result == null) {{
            result = super.{name}(value);
            memo.put(key, result);
        }}
        return result;
    }}
""")
        out.write("}\n")
    subprocess.run(["javac", "-classpath", classpath, "-d", tmp, source], check=True)
    subprocess.run(["java", "-Xss16m", "-cp", os.pathsep.join([str(classpath), tmp]),
                    "CachedBranches"], check=True)
