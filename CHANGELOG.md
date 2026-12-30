# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `brat` CLI that runs several AI coding tools in parallel on one repository: Claude Code, Aider, OpenCode, Codex, Continue, Gemini and GitHub Copilot, configured in `.brat/config.toml`.
- Crash-safe coordination state stored in [Grite](https://github.com/tokenshore/grite)'s append-only event log, so work can be recovered and audited after an agent crashes.
- Roles: the Mayor (AI orchestrator that breaks work into convoys and tasks), the Witness (spawns and monitors agent sessions), the Refinery (merge queue with CI checks) and the Deacon (cleans locks and detects orphans).
- Web dashboard (`brat-ui`) for convoys, tasks, live session logs and Mayor chat.
- MCP server and skills crates for driving brat from coding agents.

### Changed
- The repository moved to github.com/tokenshore/brat (#1).
- License metadata is MIT throughout.

### Fixed
- Restored the web dashboard build and made the header show the Meta status of the currently selected repository.

[Unreleased]: https://github.com/tokenshore/brat/commits/main
