# Ikazuchi — Product Feedback & Development Roadmap

> Simplify Code. Preserve Behavior.

**Current Version:** 0.1.0  
**Project Status:** Initial Release Completed  
**Document Type:** Internal Product Feedback & Roadmap

---

## 1. Project Evaluation

Ikazuchi has successfully reached its first public release milestone.

The project currently consists of three major parts:

| Component | Current Status |
|---|---|
| Rust Core | Implemented |
| CLI (`ikz`) | Published |
| npm Package (`@setsuwww/ikz`) | Published |
| Vue Frontend | Implemented |
| Tauri Desktop Application | Released |
| macOS ARM64 | Locally tested |
| macOS Intel | CI build target |
| Windows x64 | CI build target |
| Linux x64 | CI build target |

The initial release establishes a working foundation for a cross-platform code simplification tool.

However, successful compilation and packaging should not be confused with complete platform validation.

Windows, Linux, and macOS Intel still require actual installation and runtime testing.

### Overall Assessment

The next development phase should prioritize reliability, correctness, security, and user experience rather than rapidly introducing additional features.

---

## 2. Priority 0 — Stability & Reliability

**Objective:** Make existing functionality dependable before expanding the product.

### Rust Core

- [ ] Review all simplification rules.
- [ ] Verify that simplification preserves program behavior.
- [ ] Expand unit and integration test coverage.
- [ ] Add regression tests for previously discovered bugs.
- [ ] Test edge cases involving nested syntax and complex expressions.
- [ ] Improve error handling and diagnostic messages.
- [ ] Review memory usage and processing performance.
- [ ] Ensure deterministic output where applicable.

### Validation Engine

- [ ] Improve validation accuracy.
- [ ] Test before-and-after code comparisons.
- [ ] Identify cases where simplification changes behavior.
- [ ] Improve validation failure reporting.
- [ ] Add more test fixtures for different programming patterns.

### CLI

- [ ] Review command consistency.
- [ ] Improve invalid argument handling.
- [ ] Verify exit codes.
- [ ] Ensure JSON output remains machine-readable.
- [ ] Improve documentation and usage examples.
- [ ] Test CLI behavior on supported operating systems.

**Success Criteria:**

Existing features should work consistently, produce predictable results, and provide useful errors when something goes wrong.

---

## 3. Priority 1 — Cross-Platform Quality

**Objective:** Ensure Ikazuchi behaves consistently across supported operating systems.

### macOS

- [ ] Test Apple Silicon installation.
- [ ] Test Intel installation.
- [ ] Configure proper Developer ID code signing.
- [ ] Configure Apple notarization.
- [ ] Verify DMG installation and application launching.
- [ ] Test application permissions and filesystem access.

### Windows

- [ ] Test MSI installation.
- [ ] Test NSIS installation if distributed.
- [ ] Verify application startup.
- [ ] Test filesystem access.
- [ ] Test file selection and processing.
- [ ] Review Windows security warnings and signing requirements.

### Linux

- [ ] Test AppImage execution.
- [ ] Test Debian package installation.
- [ ] Test RPM installation if distributed.
- [ ] Verify WebKitGTK compatibility.
- [ ] Test filesystem permissions.
- [ ] Verify behavior on more than one Linux distribution.

### CI/CD

- [ ] Keep platform builds isolated.
- [ ] Add automated Rust checks.
- [ ] Add frontend production build checks.
- [ ] Add automated tests before release.
- [ ] Validate generated release artifacts.
- [ ] Generate SHA-256 checksums.
- [ ] Publish releases only when all required jobs succeed.

**Success Criteria:**

Users can install and launch Ikazuchi without requiring development tools or manual workarounds.

---

## 4. Priority 2 — Desktop Experience

**Objective:** Improve the desktop application without introducing unnecessary complexity.

### User Experience

- [ ] Review navigation consistency.
- [ ] Improve empty states.
- [ ] Improve loading states.
- [ ] Improve processing feedback.
- [ ] Improve error presentation.
- [ ] Add clear success and failure notifications.
- [ ] Ensure responsive layouts.
- [ ] Review accessibility and keyboard navigation.

### Code Processing Experience

- [ ] Improve editor usability.
- [ ] Improve syntax highlighting.
- [ ] Improve before-and-after comparisons.
- [ ] Improve diff visualization.
- [ ] Make validation results easier to understand.
- [ ] Improve file and folder selection workflows.

### History

- [ ] Improve history navigation.
- [ ] Add useful filtering.
- [ ] Improve previous-result inspection.
- [ ] Verify history persistence.
- [ ] Review storage performance.

### Performance

- [ ] Measure application startup time.
- [ ] Measure memory consumption.
- [ ] Measure large-project processing time.
- [ ] Optimize expensive frontend operations.
- [ ] Avoid unnecessary background processing.

**Design Principle:**

Keep the existing visual identity consistent. Prioritize clarity, usability, and responsiveness over decorative effects.

---

## 5. Priority 3 — Core Capabilities

**Objective:** Expand Ikazuchi's usefulness as a code simplification tool.

Potential development directions:

### Language Support

- [ ] Evaluate additional programming language support.
- [ ] Improve JavaScript and TypeScript handling.
- [ ] Evaluate JSX and TSX support.
- [ ] Investigate language-specific simplification strategies.
- [ ] Establish language support boundaries and limitations.

### Simplification Engine

- [ ] Introduce more simplification rules.
- [ ] Improve rule prioritization.
- [ ] Avoid conflicting transformations.
- [ ] Improve code readability analysis.
- [ ] Add configurable simplification levels.
- [ ] Provide explanations for applied transformations.

### Analysis

- [ ] Improve component scanning.
- [ ] Improve complexity reporting.
- [ ] Identify duplicated code patterns.
- [ ] Improve warnings and recommendations.
- [ ] Generate more informative reports.

**Important:**

New simplification rules must not be introduced at the expense of behavioral correctness.

A smaller codebase is not automatically a better codebase.

---

## 6. Priority 4 — Distribution & Maintenance

**Objective:** Make Ikazuchi easier to install, update, and maintain.

### Release Management

- [ ] Establish consistent versioning.
- [ ] Maintain separate CLI and Desktop release workflows.
- [ ] Document release procedures.
- [ ] Maintain changelogs.
- [ ] Verify release checksums.
- [ ] Preserve backward compatibility where practical.

### Automatic Updates

- [ ] Evaluate Tauri Updater.
- [ ] Establish secure update signing.
- [ ] Store private signing keys securely.
- [ ] Configure update manifests.
- [ ] Test update installation.
- [ ] Test interrupted and failed updates.
- [ ] Provide clear update notifications.

### Documentation

- [ ] Improve README.
- [ ] Document CLI commands.
- [ ] Document supported platforms.
- [ ] Document installation procedures.
- [ ] Document simplification behavior.
- [ ] Add troubleshooting guides.
- [ ] Document known limitations.

---

## 7. Suggested Version Roadmap

This roadmap is a proposal, not a commitment to ship every feature in a specific release.

| Version | Focus |
|---|---|
| 0.1.0 | Initial release |
| 0.1.x | Bug fixes and stability |
| 0.2.0 | Core engine improvements |
| 0.3.0 | Desktop UX and workflow improvements |
| 0.4.0 | Cross-platform distribution and update infrastructure |
| 0.5.0 | Expanded analysis and simplification capabilities |
| 1.0.0 | Stable product release |

### Requirements Before 1.0.0

- [ ] Core functionality is reliable.
- [ ] Simplification behavior is thoroughly tested.
- [ ] Validation is dependable.
- [ ] Supported platforms have been tested.
- [ ] Installation and distribution are documented.
- [ ] Security configuration has been reviewed.
- [ ] Release procedures are reproducible.
- [ ] Known limitations are documented.

---

## 8. Development Principles

All future development should follow these principles:

1. **Correctness over cleverness.** Never sacrifice code behavior for shorter output.
2. **Stability over feature quantity.** Existing features must remain dependable.
3. **Performance with purpose.** Optimize measurable bottlenecks.
4. **Security by design.** Review filesystem access, permissions, update integrity, and application boundaries.
5. **Consistent experience.** CLI and Desktop should represent the same product.
6. **Maintainable architecture.** Avoid unnecessary dependencies and tightly coupled modules.
7. **Test before release.** Every meaningful change should have appropriate verification.
8. **Document decisions.** Important architectural and product decisions should be recorded.

---

## 9. Final Product Direction

Ikazuchi should evolve into a reliable developer tool that helps people understand, simplify, and improve their code without compromising its behavior.

The objective is not to become another code formatter or merely a collection of optimization commands.

The long-term goal is to provide a thoughtful code analysis and simplification workflow with reliable results.

**Simplify Code. Preserve Behavior.**

---

*This document should be reviewed and updated after every major development milestone.*
