# CHANGELOG

All notable changes to the **System Canon** project are documented in this file.

This project follows a deterministic documentation lifecycle. Every published release represents a stable canonical snapshot.

---

# Unreleased

## Added

- SC-017 — Канон ведения, согласованности и сохранности документации.

## Removed

- UNIVERSAL_CI_CONTROL_CANON.md — универсальный канон обязательного управления CI через CONTROL_FLAG=1 удалён из состава System Canon.

## Changed

- SC-017 version 1.1.0: закреплено единственное нормативное место документации — удалённая ветка main; введены обязательные проверки согласованности, актуальности, индекса и подтверждения публикации.
- SC-016 version 1.1.0: добавлена прямая нормативная связь со SC-017.
- DOCUMENT_INDEX.md актуализирован в соответствии с названием и версией SC-017.

---

# Version 0.1.0

**Status:** Initial Public Repository

**Release Date:** TBD

## Added

- Initial repository structure
- Documentation framework
- Canonical publication workflow
- Repository organization
- Document lifecycle model

### Repository

Created the following directories:

```text
assets/
docs/
drafts/
    archive/
    discussions/
    ideas/
    proposals/
references/
```

### Core Documents

Added:

- README.md
- DOCUMENT_INDEX.md
- CHANGELOG.md
- ROADMAP.md
- LICENSE

### Foundation

Initialized the Foundation document series.

Reserved:

- SC-000 — Cover
- SC-001 — Manifest
- SC-002 — Principles
- SC-003 — Glossary
- SC-004 — Document Template
- SC-005 — Terminology
- SC-010 — Publication & Release Lifecycle

---

# Versioning Policy

System Canon follows Semantic Versioning.

```
MAJOR.MINOR.PATCH
```

Meaning:

- **MAJOR** — incompatible structural or canonical changes.
- **MINOR** — new canonical documents or significant extensions.
- **PATCH** — editorial corrections, clarifications, formatting improvements.

Example:

```text
0.1.0
0.2.0
0.3.0

1.0.0
```

---

# Release Policy

Each release represents a stable canonical snapshot.

Every public release may be archived through Zenodo and assigned a permanent DOI.

---

# Historical Integrity

Published releases are never rewritten.

Corrections are introduced through subsequent versions.

The complete publication history remains publicly available.

---

# Repository Milestones

| Version | Status | Description |
|----------|--------|-------------|
| 0.1.0 | Initial | Repository initialized |
| 1.0.0 | Planned | First stable System Canon release |

---

© Dextr Group
