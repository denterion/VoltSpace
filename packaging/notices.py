"""Inventory crates Cargo resolves for a target, including test/build tools."""
import argparse
import json
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("target")
parser.add_argument("out", type=Path)
args = parser.parse_args()
meta = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", args.target
]))
packages = sorted((p for p in meta["packages"] if p["source"]), key=lambda p:p["id"])
roots = {p["name"]: Path(p["manifest_path"]).parent for p in packages}
extra = Path(__file__).parent / "licenses"
approved = {line.split("|")[3].strip() for line in
            Path("docs/DEPENDENCIES.md").read_text(encoding="utf-8").splitlines()
            if line.startswith("| [")}
args.out.mkdir(parents=True, exist_ok=True)
missing = []
with (args.out/"DEPENDENCY-LICENSES.txt").open("w",encoding="utf-8",newline="\n") as out:
    print("Cargo inventory including build and development dependencies",args.target,file=out)
    for p in packages:
        name,version = p["name"],p["version"]
        root = Path(p["manifest_path"]).parent
        print(f"\n=== {name} {version} | {p['license']} | https://crates.io/crates/{name}/{version}",file=out)
        print(", ".join(p["authors"]),file=out)
        candidates = [f for f in root.rglob("*") if f.is_file() and (
            f.name.lower().startswith(("license","licence","copying","copyright","notice","unlicense"))
            or (name=="epaint_default_fonts" and f.suffix==".txt")
            or f.parent.name.lower()=="licenses" or str(f.relative_to(root))==p["license_file"])]
        # Some workspace crates publish license files only at the upstream root.
        if name in {"faer","faer-traits","mutants","pulp-wasm-simd-flag"} or name.startswith(("equator","nano-gemm")):
            family = next(k for k in ("faer","mutants","pulp-wasm-simd-flag","equator","nano-gemm") if name.startswith(k))
            candidates.append(extra/(family+".txt"))
        if not candidates and "Apache-2.0" in (p["license"] or ""):
            candidates.append(roots["bevy"]/"LICENSE-APACHE")
        if not candidates and p["license"]=="MIT-0":
            candidates.append(roots["encase"]/"LICENSE")
        if not candidates or p["license"] not in approved:
            missing.append((name,version,p["license"]))
        for f in sorted(candidates):
            data=f.read_bytes()
            if b"\0" in data: raise ValueError(f.name)
            label = f.relative_to(root).as_posix() if f.is_relative_to(root) else f.name
            print(f"\n--- {label}\n",data.decode("utf-8-sig"),file=out)
print(len(packages),"dependencies",sorted(set(p["license"] or "" for p in packages)))
print("Review",missing)
if missing: raise SystemExit(1)
