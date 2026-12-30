#!/usr/bin/env python3
"""Build the static NeTracker GitHub Pages site with zero external dependencies."""

from __future__ import annotations

import argparse
import pathlib
import re
import shutil
import sys


def read_cargo_metadata(cargo_path: pathlib.Path) -> tuple[str, str]:
    text = cargo_path.read_text(encoding="utf-8")
    ver_m = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not ver_m:
        raise RuntimeError(f"Could not read version from {cargo_path}")
    key_m = re.search(r'^updater_public_key\s*=\s*"([0-9a-fA-F]{64})"', text, re.MULTILINE)
    if not key_m:
        raise RuntimeError(f"Could not read updater_public_key from {cargo_path}")
    return ver_m.group(1), key_m.group(1)


def read_latest_date(changelog_path: pathlib.Path, version: str) -> str:
    if not changelog_path.is_file():
        return "latest"
    text = changelog_path.read_text(encoding="utf-8")
    m = re.search(rf"^##\s*\[{re.escape(version)}\]\s*-\s*(\d{{4}}-\d{{2}}-\d{{2}})", text, re.MULTILINE)
    if m:
        return m.group(1)
    fallback = re.search(r"^##\s*\[[^\]]+\]\s*-\s*(\d{4}-\d{2}-\d{2})", text, re.MULTILINE)
    return fallback.group(1) if fallback else "latest"


def build(out_dir: pathlib.Path) -> None:
    root = pathlib.Path(__file__).resolve().parent.parent
    site_src = root / "site"
    assets_src = root / "assets"

    version, pubkey = read_cargo_metadata(root / "Cargo.toml")
    release_date = read_latest_date(root / "CHANGELOG.md", version)

    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "assets").mkdir(parents=True, exist_ok=True)

    html = (site_src / "index.html").read_text(encoding="utf-8")
    html = (
        html.replace("{{VERSION}}", version)
        .replace("{{PUBKEY}}", pubkey)
        .replace("{{RELEASE_DATE}}", release_date)
    )
    if "{{" in html or "}}" in html:
        raise RuntimeError("Unresolved template placeholder found in site/index.html")

    (out_dir / "index.html").write_text(html, encoding="utf-8")
    shutil.copy2(site_src / "styles.css", out_dir / "styles.css")
    shutil.copy2(site_src / "app.js", out_dir / "app.js")
    shutil.copy2(assets_src / "preview.jpg", out_dir / "assets" / "preview.jpg")
    shutil.copy2(assets_src / "logo.svg", out_dir / "assets" / "logo.svg")
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")

    # Verify required local assets exist in output
    for rel in ["index.html", "styles.css", "app.js", "assets/preview.jpg", "assets/logo.svg", ".nojekyll"]:
        if not (out_dir / rel).is_file():
            raise RuntimeError(f"Missing built artifact: {out_dir / rel}")

    print(f"Built NeTracker Pages site v{version} ({release_date}) -> {out_dir}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Build NeTracker GitHub Pages site")
    parser.add_argument("--out", default="_site", help="Output directory (default: _site)")
    args = parser.parse_args()
    build(pathlib.Path(args.out).resolve())
    return 0


if __name__ == "__main__":
    sys.exit(main())
