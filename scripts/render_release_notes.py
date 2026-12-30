#!/usr/bin/env python3
"""Render simple, end-user GitHub Release notes with a download badge table."""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys


def extract_version_section(changelog_path: pathlib.Path, version: str) -> str:
    if not changelog_path.is_file():
        return ""
    lines = changelog_path.read_text(encoding="utf-8").splitlines()
    target = f"## [{version}]"
    collecting = False
    out: list[str] = []
    for line in lines:
        if line.startswith(target):
            collecting = True
            continue
        if collecting and line.startswith("## ["):
            break
        if collecting:
            out.append(line)
    return "\n".join(out).strip()


def extract_highlights(section: str) -> str:
    if not section:
        return ""
    lines = section.splitlines()
    has_highlights = any(line.strip().lower() == "### highlights" for line in lines)
    if not has_highlights:
        return section.strip()

    collecting = False
    out: list[str] = []
    for line in lines:
        stripped = line.strip()
        if stripped.lower() == "### highlights":
            collecting = True
            continue
        if collecting and stripped.startswith("### "):
            break
        if collecting:
            out.append(line)
    return "\n".join(out).strip()


def fallback_git_log() -> str:
    try:
        raw = subprocess.check_output(
            ["git", "log", "-n", "6", "--pretty=format:- %s"],
            text=True,
            stderr=subprocess.DEVNULL,
        )
        return raw.strip()
    except Exception:
        return "- Maintenance updates and bug fixes."


def badge_link(label: str, message: str, color: str, url: str, logo: str = "") -> str:
    logo_param = f"&logo={logo}&logoColor=white" if logo else ""
    img = (
        f"https://img.shields.io/badge/{label}-{message}-{color}"
        f"?style=for-the-badge{logo_param}"
    )
    return f'<a href="{url}"><img src="{img}" alt="{label} {message}" /></a>'


def render_notes(
    version: str,
    tag: str,
    repo: str,
    rollback_lock: str,
    prerelease: bool,
    include_macos: bool,
    branch: str,
    commit: str,
    changelog_path: pathlib.Path,
) -> str:
    section = extract_version_section(changelog_path, version)
    highlights = extract_highlights(section) or fallback_git_log()

    base = f"https://github.com/{repo}/releases/download/{tag}"
    changelog_url = f"https://github.com/{repo}/blob/main/CHANGELOG.md"

    win_badge = badge_link(
        "Portable", "x64", "2563EB", f"{base}/NeTracker-Windows-x64.zip", "windows"
    )
    linux_badge = badge_link(
        "tar.gz", "x64", "EA580C", f"{base}/NeTracker-Linux-x64.tar.gz", "linux"
    )
    if include_macos:
        mac_cell = (
            badge_link("ZIP", "ARM64", "334155", f"{base}/NeTracker-macOS-ARM64.zip", "apple")
            + "<br />"
            + badge_link("ZIP", "Intel", "475569", f"{base}/NeTracker-macOS-Intel.zip", "apple")
        )
    else:
        mac_cell = "<sub>Building macOS archives (attaches automatically)...</sub>"

    verify_cell = (
        badge_link("SHA256", "SUMS", "16A34A", f"{base}/SHA256SUMS.txt")
        + " "
        + badge_link("Ed25519", "SIG", "D97706", f"{base}/SHA256SUMS.txt.sig")
        + "<br />"
        + badge_link("Source", "ZIP", "1E293B", f"{base}/NeTracker-Source.zip", "github")
    )

    rocket = "\U0001F680"
    box = "\U0001F4E6"

    meta_parts = [f"Tag: `{tag}`"]
    if prerelease:
        meta_parts.insert(0, "**Test Pre-Release**")
        if branch:
            meta_parts.append(f"Branch: `{branch}`")
    if commit:
        meta_parts.append(f"Commit: `{commit}`")
    if rollback_lock:
        lock = rollback_lock if rollback_lock.startswith("v") else f"v{rollback_lock}"
        meta_parts.append(f"Rollback-Lock: `{lock}`")
    meta_parts.append(f"[Technical Changelog]({changelog_url})")
    footer = "<sub>" + " | ".join(meta_parts) + "</sub>"

    return (
        f"## {rocket} Highlights\n\n"
        f"{highlights}\n\n"
        f"## {box} Download\n\n"
        f"| System | Download |\n"
        f"| --- | --- |\n"
        f"| **Windows** | {win_badge} |\n"
        f"| **macOS** | {mac_cell} |\n"
        f"| **Linux** | {linux_badge} |\n"
        f"| **Verification & Source** | {verify_cell} |\n\n"
        f"{footer}\n"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="Render GitHub Release notes")
    parser.add_argument("--version", required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--rollback-lock", default="")
    parser.add_argument("--prerelease", default="false")
    parser.add_argument("--include-macos", default="false")
    parser.add_argument("--branch", default="")
    parser.add_argument("--commit", default="")
    parser.add_argument("--changelog", default="CHANGELOG.md")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    notes = render_notes(
        version=args.version.lstrip("vV"),
        tag=args.tag,
        repo=args.repo,
        rollback_lock=args.rollback_lock,
        prerelease=args.prerelease.lower() == "true",
        include_macos=args.include_macos.lower() == "true",
        branch=args.branch,
        commit=args.commit,
        changelog_path=pathlib.Path(args.changelog),
    )
    pathlib.Path(args.out).write_text(notes, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
