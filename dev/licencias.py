#!/usr/bin/env python3
"""Junta las licencias de las bibliotecas que van dentro del .exe en THIRD-PARTY-LICENSES.txt."""
import glob, os, re, subprocess

os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
args = ["tree", "--target", "x86_64-pc-windows-gnu", "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}|{l}|{r}"]
tree = subprocess.run(["dev/cargo.sh", *args], capture_output=True, text=True, check=True).stdout
crates = sorted({l.replace(" (*)", "") for l in tree.splitlines() if l and not l.startswith("restat ")})
out = ["restat.exe includes these Rust libraries and the Asap typeface. Each one keeps its own license.\nrestat.exe incluye estas bibliotecas de Rust y la letra Asap. Cada una conserva su licencia.\n"]
texts = {}
for c in crates:
    name, licence, repo = c.split("|")
    crate, version = re.match(r"(\S+) v(\S+)", name).groups()
    out.append(f"- {crate} {version}: {licence} ({repo})")
    folder = glob.glob(f"target/cargo/registry/src/*/{crate}-{version}")[0]
    files = [f for f in sorted(os.listdir(folder)) if re.match(r"(?i)(licen[sc]e|copying|notice|unlicense)", f)]
    if not files:
        print("sin archivo de licencia:", crate, licence)
    for f in files:
        path = os.path.join(folder, f)
        if os.path.isfile(path):
            text = open(path, encoding="utf-8", errors="replace").read().strip()
            texts.setdefault(" ".join(text.split()), (text, []))[1].append(f"{crate} ({f})")
for text, who in texts.values():
    out.append("\n" + "=" * 80 + "\n" + ", ".join(who) + "\n\n" + text)
ofl = open("assets/letra/OFL.txt", encoding="utf-8").read().strip()
out.append("\n" + "=" * 80 + "\nAsap (typeface)\n\n" + ofl)
open("THIRD-PARTY-LICENSES.txt", "w", encoding="utf-8").write("\n".join(out) + "\n")
print(len(crates), "bibliotecas")
