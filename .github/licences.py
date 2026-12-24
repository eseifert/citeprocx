"""Prints the licence texts of all crates that a crate needs to run.

The output of `cargo metadata` is the input: licences.py PACKAGE [STD] < metadata.json
STD is the file COPYRIGHT-library.html of a Rust toolchain, whose texts are added.
"""

import html
import json
import pathlib
import re
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
data = json.load(sys.stdin)
packages = {package["id"]: package for package in data["packages"]}
nodes = {node["id"]: node for node in data["resolve"]["nodes"]}

todo = [i for i, package in packages.items() if package["name"] == sys.argv[1]]
found = set()
while todo:
    current = todo.pop()
    if current in found:
        continue
    found.add(current)
    for dependency in nodes[current]["deps"]:
        # Those for tests and build scripts are not part of the library.
        if any(kind["kind"] is None for kind in dependency["dep_kinds"]):
            todo.append(dependency["pkg"])

# Many crates share the same text.
texts = {}
for package in sorted((packages[i] for i in found), key=lambda p: p["name"]):
    if package["source"] is None:
        continue
    files = pathlib.Path(package["manifest_path"]).parent.glob("LICENSE*")
    files = sorted(files)
    if not files:
        sys.exit(f"{package['name']} has no licence text")
    for file in files:
        text = file.read_text(encoding="utf-8").strip()
        name = f"{package['name']} {package['version']} ({package['license']})"
        texts.setdefault(text, []).append(name)

if len(sys.argv) > 2:
    page = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
    # A part for each crate, with a heading and all of its files.
    parts = re.split(r"<h3>\W*([\w.+-]+)</h3>", page)
    if len(parts) < 20:
        sys.exit(f"{sys.argv[2]} is not what this script expects")
    for name, part in zip(parts[1::2], parts[2::2]):
        for text in re.findall(r"<pre>(.*?)</pre>", part, re.DOTALL):
            texts.setdefault(html.unescape(text).strip(), []).append(f"{name} (standard library)")

print("This library contains code from the Rust standard library and the crates below.")
for text, names in texts.items():
    print("\n" + "=" * 72)
    print("\n".join(dict.fromkeys(names)))
    print("=" * 72 + "\n")
    print(text)
