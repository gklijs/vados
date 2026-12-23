#!/usr/bin/env python3
"""Writes assets/mermaid/integrity.txt: the Subresource Integrity hash of every
file a browser loads when a diagram page imports Mermaid's ESM build from
jsDelivr (the entry module and its chunks).

The hashes come from the npm package itself, not from the CDN: the tarball is
checked against the sha512 the npm registry publishes for that version, and
read in memory without unpacking. `--check-cdn` then fetches every file from
jsDelivr and compares, which shows browsers will accept what it serves.

Run it with the version in `src/mermaid.rs`'s DEFAULT_SCRIPT whenever that
changes, and keep tests/browser/package.json's mermaid on the same version:

    python3 -I scripts/mermaid-integrity.py 13.0.0 --check-cdn
"""

import argparse
import base64
import hashlib
import io
import json
import posixpath
import re
import sys
import tarfile
import urllib.request
from pathlib import Path

ENTRY = "mermaid.esm.min.mjs"
CDN = "https://cdn.jsdelivr.net/npm/mermaid@{version}/dist/"
OUTPUT = Path(__file__).resolve().parent.parent / "assets" / "mermaid" / "integrity.txt"
# Relative module specifiers in static and dynamic imports of the minified build.
IMPORT = re.compile(rb"""(?:\bfrom|\bimport)\s*\(?\s*["'](\.{1,2}/[^"']+)["']""")
# Mermaid 13's lazy imports, `import(u("chunks/x.mjs"))`: the helper resolves
# the path against dist/, the entry's folder, wherever the call is.
BASE_IMPORT = re.compile(rb"""\bimport\(\s*[\w$]+\(\s*["']([^"'./][^"']*\.mjs)["']\s*\)""")


def get(url):
    request = urllib.request.Request(url, headers={"User-Agent": "vados-mermaid-integrity"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def sri(data):
    return "sha384-" + base64.b64encode(hashlib.sha384(data).digest()).decode()


def package_files(version):
    metadata = json.loads(get(f"https://registry.npmjs.org/mermaid/{version}"))
    expected = metadata["dist"]["integrity"]
    if not expected.startswith("sha512-"):
        sys.exit(f"unexpected npm integrity {expected}")
    tarball = get(metadata["dist"]["tarball"])
    actual = "sha512-" + base64.b64encode(hashlib.sha512(tarball).digest()).decode()
    if actual != expected:
        sys.exit("the npm tarball doesn't match the registry's integrity")
    files = {}
    with tarfile.open(fileobj=io.BytesIO(tarball), mode="r:gz") as archive:
        for member in archive.getmembers():
            name = member.name.removeprefix("package/dist/")
            if not member.isfile() or name == member.name or not name.endswith(".mjs"):
                continue
            files[name] = archive.extractfile(member).read()
    if ENTRY not in files:
        sys.exit(f"{ENTRY} is missing from the package")
    return files


def reachable_modules(files):
    """The entry and every module it can reach by import, all in the package.

    Mermaid 12 kept the ESM build's chunks in their own folder; Mermaid 13
    shares `chunks/` with its other builds, so the import graph decides."""
    seen, todo = set(), [ENTRY]
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        targets = [posixpath.join(posixpath.dirname(name), s.decode()) for s in IMPORT.findall(files[name])]
        targets += [s.decode() for s in BASE_IMPORT.findall(files[name])]
        for target in map(posixpath.normpath, targets):
            if target not in files:
                sys.exit(f"{name} imports {target}, which isn't in the package")
            todo.append(target)
    return seen


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("version")
    parser.add_argument("--check-cdn", action="store_true", help="compare with what jsDelivr serves")
    args = parser.parse_args()
    if not re.fullmatch(r"\d+\.\d+\.\d+", args.version):
        sys.exit("give an exact version, such as 13.0.0")
    files = package_files(args.version)
    reachable = reachable_modules(files)
    if args.check_cdn:
        base = CDN.format(version=args.version)
        for name in sorted(reachable):
            if get(base + name) != files[name]:
                sys.exit(f"jsDelivr serves a different {name}")
    lines = [
        "# Written by scripts/mermaid-integrity.py; don't edit by hand.",
        f"# The files of Mermaid's ESM build, relative to {CDN}",
        f"version {args.version}",
    ]
    lines += [f"{name} {sri(files[name])}" for name in sorted(reachable)]
    OUTPUT.parent.mkdir(exist_ok=True)
    OUTPUT.write_text("\n".join(lines) + "\n")
    print(f"{len(reachable)} modules written to {OUTPUT}")


if __name__ == "__main__":
    main()
