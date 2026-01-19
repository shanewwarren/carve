# Carve Specifications

Design documentation for a CLI tool that splits large video files into transcription-ready audio chunks.

## Overview

This directory contains specifications for the project's features and systems. Each spec describes the design intent, architecture, and implementation guidance for a specific concern.

**Status Legend:**
- **Planned** - Design complete, not yet implemented
- **In Progress** - Currently being implemented
- **Implemented** - Feature complete and in production

---

## Core Features

| Spec | Status | Purpose |
|------|--------|---------|
| [cli-interface.md](./cli-interface.md) | Complete | Command-line argument parsing and configuration |
| [video-ingestion.md](./video-ingestion.md) | Complete | Reading and validating input video files |
| [silence-detection.md](./silence-detection.md) | Complete | Identifying natural break points in audio |
| [chunk-planning.md](./chunk-planning.md) | Complete | Calculating optimal split points within size limits |
| [audio-extraction.md](./audio-extraction.md) | Complete | Converting video segments to audio format |
| [output-management.md](./output-management.md) | Complete | Organizing output files and directory structure |

---

## Distribution & Updates

| Spec | Status | Purpose |
|------|--------|---------|
| [release-workflow.md](./release-workflow.md) | Planned | GitHub Actions workflow for multi-architecture releases |
| [self-update.md](./self-update.md) | Planned | CLI command to check for and install newer versions |
| [installation.md](./installation.md) | Planned | Install script and distribution methods for end users |

---

## Using These Specs

### For Implementers

1. **Read the spec first** before writing code
2. **Check existing code** - specs describe intent, code describes reality
3. **Follow the patterns** outlined in each spec's Architecture section
4. **Update status** when implementation begins/completes

### For Reviewers

1. **Compare against spec** during code review
2. **Flag deviations** that aren't documented
3. **Propose spec updates** when implementation reveals better approaches

### Updating Specs

Specs are living documents. Update them when:
- Implementation reveals a better approach
- Requirements change
- New edge cases are discovered

---

## Related Documentation

- [CLAUDE.md](../CLAUDE.md) - Project-level AI guidance
