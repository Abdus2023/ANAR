# ANAR Documentation

**Repository:** `Abdus2023/ANAR`
**Date:** 2026-07-22

---

## Where to Start

| You are... | Start here |
|------------|-----------|
| New to the project | [`RESEARCH.md`](../RESEARCH.md) → [`docs/ARCHITECTURE_DIAGRAMS.md`](ARCHITECTURE_DIAGRAMS.md) |
| Preparing to contribute | [`docs/DEVELOPER_GUIDE.md`](DEVELOPER_GUIDE.md) |
| Reviewing the architecture | [`docs/ARCHITECTURE_DECISIONS.md`](ARCHITECTURE_DECISIONS.md) → [`docs/DEPENDENCY_GRAPH.md`](DEPENDENCY_GRAPH.md) |
| Auditing implementation status | [`ANALYSIS.md`](../ANALYSIS.md) → [`docs/REQUIREMENTS_TRACEABILITY.md`](REQUIREMENTS_TRACEABILITY.md) |
| Planning what to build next | [`docs/ROADMAP.md`](ROADMAP.md) |
| Finding where something lives | [`docs/COMPONENT_MAPPING.md`](COMPONENT_MAPPING.md) |
| Checking test coverage | [`docs/TEST_COVERAGE.md`](TEST_COVERAGE.md) |
| Verifying a requirement | [`docs/VERIFICATION_MATRIX.md`](VERIFICATION_MATRIX.md) |

---

## Document Index

### Vision

| Document | Description |
|----------|-------------|
| [`RESEARCH.md`](../RESEARCH.md) | Full research specification: 65-part formal definition of ANAR as an Agent Operating System. Explains the motivation, architecture, and theoretical foundation. |

### Assessment

| Document | Description |
|----------|-------------|
| [`ANALYSIS.md`](../ANALYSIS.md) | Deep analysis of the implementation against the research vision. Covers architecture evaluation, 12 categorized bugs, test gaps, milestone-based recommendations, and comparative positioning. |

### Architecture

| Document | Description | Audience |
|----------|-------------|----------|
| [`ARCHITECTURE.md`](../ARCHITECTURE.md) | System overview, crate dependency graph, execution pipeline, memory hierarchy, scheduling layers. | Everyone |
| [`ARCHITECTURE_DIAGRAMS.md`](ARCHITECTURE_DIAGRAMS.md) | 7 ASCII diagrams: runtime lifecycle, agent cognitive loop, memory flow, event propagation, scheduler workflow, policy enforcement, full stack. | Contributors, reviewers |
| [`ARCHITECTURE_DECISIONS.md`](ARCHITECTURE_DECISIONS.md) | 12 Architecture Decision Records with context, rationale, consequences, and alternatives considered. | Contributors |
| [`COMPONENT_MAPPING.md`](COMPONENT_MAPPING.md) | Every RESEARCH.md component mapped to exact file:line. Includes dependency matrix and file size heatmap. | New contributors |
| [`DEPENDENCY_GRAPH.md`](DEPENDENCY_GRAPH.md) | Visual crate graph with integration status on every edge (✅ consumed / ⚠️ partial / 🔲 unused). | Architects |

### Verification

| Document | Description | Audience |
|----------|-------------|----------|
| [`REQUIREMENTS_TRACEABILITY.md`](REQUIREMENTS_TRACEABILITY.md) | 65 requirements traced from RESEARCH.md → implementation → tests → verification status. | Maintainers, reviewers |
| [`VERIFICATION_MATRIX.md`](VERIFICATION_MATRIX.md) | 112 verification items with method (UT/IT/SI/FM), location, and pass/fail status. | Reviewers, future releases |
| [`TEST_COVERAGE.md`](TEST_COVERAGE.md) | 42-test inventory, coverage gaps per crate, bug-to-test mapping, and recommended additions. | Developers |

### Execution

| Document | Description | Audience |
|----------|-------------|----------|
| [`ROADMAP.md`](ROADMAP.md) | 5-release plan (v0.1–v1.0) with concrete deliverables, acceptance criteria, bug→release mapping. | Maintainers, project managers |

### Development

| Document | Description | Audience |
|----------|-------------|----------|
| [`DEVELOPER_GUIDE.md`](DEVELOPER_GUIDE.md) | Workspace layout, coding conventions, how to add a scheduling policy or crate, testing patterns, debugging tips, contribution workflow. | Contributors |

---

## Project Snapshot

```
15 crates  │  5,878 lines of Rust  │  42 tests  │  3 examples  │  12 known bugs
```

| Dimension | Maturity |
|-----------|----------|
| Architecture | ★★★★★ 95% |
| Core abstractions | ★★★★☆ 90% |
| Subsystem implementations | ★★★☆☆ 70% |
| Subsystem integration | ★★☆☆☆ 40% |
| Production readiness | ★☆☆☆☆ 20–30% |

**Current focus:** [Milestone 1](ROADMAP.md) — Stable Runtime (fix event path, wire scheduler, make examples pass).

---

## Quick Links

- **Repository:** <https://github.com/Abdus2023/ANAR>
- **Bug list:** [`ANALYSIS.md` §5](../ANALYSIS.md#5-critical-bugs--correctness-issues)
- **Next release:** [`ROADMAP.md` §v0.1](ROADMAP.md)
- **How to contribute:** [`DEVELOPER_GUIDE.md` §8](DEVELOPER_GUIDE.md#8-contribution-workflow)

---

*Generated 2026-07-22.*
