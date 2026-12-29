"""Build a consolidated Windows dependency list and de-duplicate shared license texts."""
from pathlib import Path
import subprocess, re
from collections import defaultdict

root = Path(__file__).resolve().parent
registry = Path.home() / ".cargo/registry/src"
tree = subprocess.check_output(["cargo","tree","--manifest-path",str(root / "Cargo.toml"),"--offline","--locked","--edges","normal","--prefix","none","--format","{p} {l}"],encoding="utf-8")
packages = {}
for line in tree.splitlines():
    m = re.match(r"^([\w-]+) v([^ ]+) (.*)$",line)
    if not m or m[1] == "anxur":
        continue
    packages[m[1] + "-" + m[2]] = m[3].replace(" (*)","").replace("(proc-macro) ","")

result=["AnxuR 0.6.0  |  Third-party software notices",
    "Slint is used under the Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0.",
    "Icons from Lucide. Offline calendar labels derived from lunar-typescript.",
    "SQLite is in the public domain. See https://sqlite.org/copyright.html.", ""]
texts=defaultdict(list)
for path in sorted((root / "licenses").glob("*")):
    texts[path.read_text(encoding="utf-8")].append(path.stem)
for name,license in sorted(packages.items()):
    result.append(name + "  " + license)
    if "LicenseRef-Slint" in license:
        continue
    folder=next(registry.glob("*/"+name))
    docs=[f for f in folder.iterdir() if f.is_file() and f.name.lower().startswith(("license","licence","copying","notice","copyright","unlicense"))]
    for f in docs:
        texts[f.read_text(encoding="utf-8",errors="replace").strip()].append(name)
    if not docs:
        print("No root license",name,license)
for body,names in texts.items():
    result.extend(["","-"*65,", ".join(names),"",body])
(root.parent / "release/0.6.0/THIRD-PARTY-NOTICES.txt").write_text("\n".join(result),encoding="utf-8")
