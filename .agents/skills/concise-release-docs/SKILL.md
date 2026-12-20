---
name: concise-release-docs
description: >-
  Enforces concise, zero-slop, high-signal technical writing with full detail and motivation
  preservation for git commits, CHANGELOG.md, README.md, git tags, and GitHub release notes.
  Use before writing or editing any commit message, changelog entry, README section,
  tag annotation, or release description in this repository.
---

# Concise Release & Repository Docs

Minimize reading time while maximizing information density. Compress phrasing, never meaning.

## Scope

Apply to all repository prose:
- Git commit messages
- `CHANGELOG.md`
- `README.md`
- Git tag annotations and GitHub Release descriptions (including CI templates in `.github/workflows/`)

## Rules

1. **Cut Fluff, Keep Substance:**
   - **Cut:** filler adjectives (`comprehensive`, `modern`, `robust`, `seamless`, `resilience`, `hardened`, `enhanced`, `cleanly`, `effortlessly`, `holistic`, `leveraging`, `ensuring`), padded clauses (`in order to`, `so that`, `which allows for`, `while preserving`, `as well as`, `designed to`), and repeating the same point across multiple sentences.
   - **Keep:** project/change motivation (**Why**), root cause -> fix, user-facing effect, file names, class/method/config keys, type IDs (`t231`, `t806`), API ranges (`API 21–36`), version transitions (`1.12.1 -> 1.14.0`), and numeric thresholds (`120ms`, `50%`, `175px`).

2. **Preserve the "Why", Not Just the "What":**
   - In `README.md`: keep a short `## Overview` (1–3 lines) explaining *why* the project exists and what problem it solves—never drop motivation when tightening structure.
   - In `CHANGELOG.md`, commits, and releases: when a change's purpose isn't obvious from the code edit alone, state the problem solved or user-visible effect in one tight clause (`Set X = Y to fix Z`, not just `Set X = Y`).

3. **Scannable Structure:**
   - **Commits:** `<type>(<scope>): <exact change>` (imperative, specific, concise).
   - **CHANGELOG / Release Notes:** Flat grouped bullets:
     `- **Topic (\`File.java\`):** Exact change + key identifiers/values + concrete effect/fix.`
     Keep each bullet 1–2 lines; avoid nested multi-sentence prose.
   - **README:** Crisp `Overview`, scannable spec table, exact build/CI steps, and one-line roadmap items.
   - **Tags / Pre-Release headers:** One compact metadata line + exact changelog section.

## Pre-Commit Audit

Before saving or committing any doc, changelog, README, tag, or release note:
1. **Fluff pass:** Delete any filler word that adds zero technical or contextual information.
2. **Substance diff (when rewriting existing text):** Compare every section and concept against the previous text—confirm no semantic section (e.g. `Overview`/Why), root cause, user-facing effect, file, or threshold was silently dropped.
3. **Scan test:** Confirm a reader can understand *why* the project/change exists and *exactly* what changed in seconds.
