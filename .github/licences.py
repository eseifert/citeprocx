"""Prints the licence texts of all crates that a crate needs to run.

The output of `cargo metadata` is the input: licences.py PACKAGE < metadata.json
"""

import json
import pathlib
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

print("This library contains code from the crates below.")
for text, names in texts.items():
    print("\n" + "=" * 72)
    print("\n".join(names))
    print("=" * 72 + "\n")
    print(text)
