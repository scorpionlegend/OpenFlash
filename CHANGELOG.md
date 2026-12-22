# Changelog

All notable changes to OpenFlash are documented here. No version has been
released yet.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
The versioning and release process is documented in the
[Development Guidelines](https://github.com/scorpionlegend/OpenFlash/wiki/Development-Guidelines).

## [Unreleased]

### Added

- Cargo workspace with one crate per runtime component.
- Core runtime interfaces - `Clock`, `Renderer`, `AudioOutput`, `Storage` and
  `HostApplication` - with documented contracts and tests.
- SWF header types and a validated `FrameBuffer` presentation view.
- CI on Windows and Linux: format, clippy, build and tests, plus MSRV and
  `cargo deny` dependency/license auditing.
- MIT license, README, project wiki, issue forms and a pull request template.
