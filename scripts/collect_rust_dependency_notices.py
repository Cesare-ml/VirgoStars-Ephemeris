"""Generate reproducible license notices from the two locked Cargo graphs.

SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
Modification (2026-11-28): retain upstream third-party license texts in packages.
"""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
DEST = ROOT / "bindings/planetary-python/python/virgostars_planetary/_licenses/THIRD_PARTY_RUST.txt"
SCIENTIFIC_NOTICES = {
    ROOT / "THIRD_PARTY_NOTICES.md": DEST.parent / "THIRD_PARTY_NOTICES.md",
    ROOT / "third_party/ERFA_LICENSE.txt": DEST.parent / "third_party/ERFA_LICENSE.txt",
}
MANIFESTS = [ROOT / "bindings/planetary-node/Cargo.toml", ROOT / "bindings/planetary-python/Cargo.toml"]


def collect():
    packages = {}
    texts = {}
    for manifest in MANIFESTS:
        result = subprocess.run(["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
                                 "--manifest-path", str(manifest)], check=True, text=True, capture_output=True)
        for package in json.loads(result.stdout)["packages"]:
            if not package.get("source"):
                continue
            key = (package["name"], package["version"])
            root = Path(package["manifest_path"]).parent
            paths = sorted(p for p in root.iterdir() if p.is_file() and
                           p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE")))
            if not paths and package["name"].startswith("napi"):
                vcs = json.loads((root / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
                commit = vcs["git"]["sha1"]
                paths = [ROOT / "third_party/napi-rs" / (commit + ".LICENSE")]
            if not paths or any(not p.is_file() for p in paths):
                raise RuntimeError(f"Missing license notice for {key}")
            refs = []
            for path in paths:
                content = path.read_bytes()
                digest = hashlib.sha256(content).hexdigest()
                texts[digest] = content
                refs.append((path.name, digest))
            previous = packages.get(key)
            value = (package.get("license") or "unspecified", refs)
            if previous is not None and previous != value:
                raise RuntimeError(f"Conflicting metadata for {key}")
            packages[key] = value
    lines = [b"Third-party Rust dependency license notices\n",
             b"Generated from the locked Node and Python Cargo graphs.\n",
             b"Each SHA-256 identifies the exact upstream license file bytes below.\n\n"]
    for (name, version), (license_expr, refs) in sorted(packages.items()):
        lines.append(f"{name} {version} [{license_expr}]\n".encode())
        for filename, digest in refs:
            lines.append(f"  {filename}: sha256 {digest}\n".encode())
    for digest, content in sorted(texts.items()):
        lines.extend((f"\n--- BEGIN sha256 {digest} ---\n".encode(), content,
                      f"\n--- END sha256 {digest} ---\n".encode()))
    return b"".join(lines)


def main():
    output = collect()
    if sys.argv[1:] == ["--check"]:
        if not DEST.is_file() or DEST.read_bytes() != output:
            raise SystemExit("Third-party notice file is stale")
        for source, target in SCIENTIFIC_NOTICES.items():
            if not target.is_file() or target.read_bytes() != source.read_bytes():
                raise SystemExit(f"Scientific notice is missing or stale: {target}")
        print("Third-party Rust notices match both locked graphs")
    elif not sys.argv[1:]:
        DEST.parent.mkdir(parents=True, exist_ok=True)
        DEST.write_bytes(output)
        for source, target in SCIENTIFIC_NOTICES.items():
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(source.read_bytes())
        print(f"Generated {DEST.relative_to(ROOT)} ({len(output)} bytes)")
    else:
        raise SystemExit("Usage: python scripts/collect_rust_dependency_notices.py [--check]")


if __name__ == "__main__":
    main()
