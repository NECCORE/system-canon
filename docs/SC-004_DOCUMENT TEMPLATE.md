# SC-004 — DOCUMENT TEMPLATE

**Document ID:** SC-004  
**Title:** Document Template  
**Status:** CANONICAL  
**Version:** 1.0.0  
**Language:** English  
**Category:** Foundation

---

# Purpose

This document defines the official template for all canonical documents within the System Canon specification.

Its purpose is to ensure consistency, readability, interoperability, and long-term maintainability across the entire documentation ecosystem.

Unless explicitly exempted by the Constitution, every canonical document shall follow this template.

---

# Design Principles

The System Canon document template is based on the following principles:

- Consistency
- Clarity
- Determinism
- Simplicity
- Technology Independence
- Long-Term Stability
- Single Responsibility

Every document shall present information in a predictable and reproducible manner.

---

# Standard Document Structure

Every canonical document shall follow the structure below.

```text
Document Metadata

Purpose

Scope

Normative Content

Rules / Definitions / Specifications

References

Revision History

Authority
```

Additional sections may be introduced when required by the nature of the document.

---

# 1. Document Metadata

Every canonical document shall begin with standardized metadata.

Required fields:

```text
Document ID
Title
Status
Version
Language
Category
Authority
```

Example:

```text
Document ID: SC-101
Title: Example Specification
Status: CANONICAL
Version: 1.0.0
Language: English
Category: Core Specification
Authority: Dextr Group
```

---

# 2. Purpose

Every document shall clearly describe:

- why it exists;
- what problem it solves;
- what role it plays within the System Canon.

The Purpose section should be concise.

---

# 3. Scope

Every document shall define its scope.

The scope shall describe:

- what is included;
- what is excluded;
- applicability boundaries.

---

# 4. Normative Content

This section contains the primary normative content of the document.

Depending on the document type, it may include:

- principles;
- definitions;
- requirements;
- specifications;
- procedures;
- models;
- constraints;
- recommendations.

This section represents the core of the document.

---

# 5. References

References may include:

- higher-level System Canon documents;
- related canonical specifications;
- external standards;
- scientific publications.

Normative references should be clearly distinguished from informative references.

---

# 6. Revision History

Every document shall maintain a transparent revision history.

Example:

| Version | Date | Description |
|----------|------|-------------|
| 1.0.0 | YYYY-MM-DD | Initial canonical release |

Historical revisions shall remain publicly accessible.

---

# 7. Authority

Every canonical document shall identify:

- governing document;
- issuing authority;
- canonical status.

Example:

```text
Authority: SC-002 — System Canon Constitution
Issued by: Dextr Group
Status: CANONICAL
```

---

# Formatting Rules

Canonical documents shall follow these formatting rules.

## Headings

Use Markdown headings.

Example:

```text
#
##
###
```

Heading hierarchy shall remain consistent.

---

## Lists

Lists shall be concise.

Ordered lists shall be used only when sequence is significant.

Unordered lists shall be used otherwise.

---

## Tables

Tables should be used for:

- metadata;
- classifications;
- comparisons;
- version history.

---

## Code Blocks

Code blocks shall be used for:

- examples;
- syntax;
- identifiers;
- templates.

---

## Terminology

All terminology shall follow:

**SC-003 — System Canon Glossary**

No document may redefine glossary terms.

---

## Naming

Document names shall follow:

```text
SC-XXX — Title
```

Example:

```text
SC-003 — Glossary
```

Document identifiers are permanent.

---

# Document Lifecycle

Every canonical document follows the lifecycle below.

```text
WORKING
      ↓
PROPOSAL
      ↓
DISCUSSION
      ↓
CANONICAL
      ↓
ARCHIVED
```

Status changes shall be documented.

---

# Compliance

A document is considered System Canon compliant when:

- the required metadata is present;
- the document follows this template;
- terminology complies with SC-003;
- authority is clearly identified;
- versioning follows the System Canon rules.

---

# Exceptions

Exceptions to this template are permitted only when:

- explicitly required by the Constitution;
- justified by the document's purpose;
- documented within the document itself.

Exceptions should remain rare.

---

# Relationship to Other Documents

This document is governed by:

- SC-002 — System Canon Constitution

This document depends upon:

- SC-003 — System Canon Glossary

This document supports:

- All canonical documents within the System Canon.

---

# Authority

This document derives its authority from the System Canon Constitution (SC-002).

Every canonical document shall conform to this template unless explicitly exempted.

---

**Authority:** Dextr Group

**Document Status:** CANONICAL

**Version:** 1.0.0

© Dextr Group
