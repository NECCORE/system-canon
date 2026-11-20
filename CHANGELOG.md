# CHANGELOG

All notable changes to the **System Canon** project are documented in this file.

This project follows a deterministic documentation lifecycle. Every published release represents a stable canonical snapshot.

---

# Unreleased

## Changed

- SC-016 version 1.4.0: закреплено безусловное правило создания и изменения всех документов только прямыми коммитами в `main`; документальная работа в дополнительных ветках и перенос через PR/MR запрещены.
- SC-017 version 1.4.0: устранено разрешение хранить документы во временных ветках программной разработки; вся документация, включая контекст незавершённой работы, ведётся непосредственно в `main`.
- DOCUMENT_INDEX.md: версии SC-016 и SC-017 обновлены до 1.4.0.

## Changed

- SC-016 version 1.3.0: введена обязательная регистрация каждой временной ветки в `main`, сохранение полного рабочего контекста, решений, результатов проверок и следующего шага; определён порядок возобновления, приостановки и архивирования.
- SC-017 version 1.3.0: документационная работа во временной ветке должна иметь актуальную запись о состоянии и контексте в `main`, чтобы не теряться при переключении между задачами.
- DOCUMENT_INDEX.md: обновлены версии SC-016 и SC-017.

## Changed

- SC-016 version 1.2.0: `main` установлена основной постоянной рабочей и интеграционной веткой по умолчанию; временные ветки разрешены для конкретной технической изоляции, а связанная документация развивается вместе с кодом.
- SC-017 version 1.2.0: устранён абсолютный запрет на временное совместное изменение кода и связанной документации в обоснованной рабочей ветке; `main` остаётся единственным нормативным источником опубликованной документации.
- DOCUMENT_INDEX.md: обновлены версии SC-016 и SC-017.

## Added

- SC-018 — Канон пересмотра архитектурных и инженерных решений.

## Changed

- SC-002 version 1.1.0: закреплён конституционный принцип доказательного пересмотра технических, архитектурных, математических, методологических и реализационных решений; уточнено различие между неизменными основополагающими принципами и пересматриваемыми способами их реализации.
- DOCUMENT_INDEX.md: добавлен SC-018, синхронизированы статусы и версии документов Foundation и Engineering.
- SC-018: установлен единый порядок оценки альтернатив, принятия изменений и сохранения исторической прослеживаемости.

## Removed

- UNIVERSAL_CI_CONTROL_CANON.md — универсальный канон обязательного управления CI через CONTROL_FLAG=1 удалён из состава System Canon.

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

```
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
