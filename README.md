# OpenFlash

OpenFlash is an independently developed, Flash-compatible runtime written from
scratch in Rust. It aims to keep legacy applications, games, animations and
other software that depend on Adobe Flash Player running on modern systems.

The runtime is at the **foundations stage**: the repository, workspace layout
and core interfaces are in place, but no SWF playback, ActionScript execution
or rendering is implemented yet. This README will only claim features once
they actually exist.

## Why OpenFlash exists

Adobe Flash Player reached end of life at the end of 2020, and content that
relied on it has been steadily losing the platform it was built for. A large
amount of that content is not just games and animations: it includes business
applications, kiosk software, educational material and desktop application
interfaces that embed the Flash ActiveX control.

OpenFlash exists to provide an independent, maintainable runtime for that
legacy content, with special attention to desktop Windows applications that
hosted Flash controls.

## Initial compatibility target

The first concrete compatibility target is **IncrediMail 2.0 and 2.5**, the
legacy Windows email client whose interface and stationery used Flash content.
Supporting IncrediMail requires both a correct Flash runtime and a faithful
Windows/ActiveX integration layer, which makes it a demanding and useful
first milestone.

Long-term, the goal is broad compatibility with legacy Flash applications,
including games, animations, interactive content and educational software.

## Development approach

- **Pure Rust implementation.** The runtime is written from scratch in Rust.
- **No other Flash runtime underneath.** OpenFlash does not use Ruffle or
  Lightspark as its runtime, and does not wrap or embed Adobe Flash Player.
- **Independent reimplementation.** Behavior is implemented from observed
  content, public specifications and test-driven comparison with the original
  player.
- **Third-party supporting libraries are permitted** where appropriate (for
  example codecs, image formats or windowing), provided they do not
  constitute another Flash runtime.

The core runtime is kept platform-independent wherever practical.
Windows-specific integration (COM, ActiveX, window hosting) lives in an
isolated crate so the rest of the project stays portable.

## Major runtime components

| Component | Crate | Purpose |
| --- | --- | --- |
| Core interfaces | `openflash-core` | Shared types, errors and runtime interfaces |
| SWF engine | `openflash-swf` | SWF container parsing, tags, assets |
| Graphics engine | `openflash-gfx` | Vector shapes, bitmaps, text, masks |
| Timeline engine | `openflash-timeline` | Frames, movie clips, sprites, playback |
| ActionScript 1/2 | `openflash-avm1` | AVM1 bytecode and execution environment |
| ActionScript 3 | `openflash-avm2` | AVM2 bytecode, object model, memory |
| Audio engine | `openflash-audio` | Flash audio decoding and playback |
| Video engine | `openflash-video` | FLV and video playback |
| Runtime APIs | `openflash-api` | Display, events, input, storage, networking |
| Windows compatibility | `openflash-windows` | COM, ActiveX, legacy app integration |
| Runtime | `openflash-runtime` | Ties the components together |

## Repository layout

```
OpenFlash/
├── Cargo.toml              # Workspace manifest
├── Cargo.lock
├── LICENSE                 # MIT
├── README.md
├── rust-toolchain.toml
├── rustfmt.toml
├── .github/workflows/      # CI (format, clippy, build, test)
└── crates/
    ├── openflash-core/
    ├── openflash-swf/
    ├── openflash-gfx/
    ├── openflash-timeline/
    ├── openflash-avm1/
    ├── openflash-avm2/
    ├── openflash-audio/
    ├── openflash-video/
    ├── openflash-api/
    ├── openflash-windows/
    └── openflash-runtime/  # Contains the `openflash` binary
```

## Building and testing

OpenFlash uses stable Rust and supports Rust **1.85 or newer** (edition 2024
requires 1.85). The minimum supported Rust version (MSRV) is declared as
`rust-version` in the workspace `Cargo.toml` and enforced by a dedicated CI
job. See the
[MSRV policy](https://github.com/scorpionlegend/OpenFlash/wiki/Development-Guidelines#msrv-policy)
for when and how it can change.

```sh
cargo build --workspace
cargo test --workspace
cargo run -p openflash-runtime
```

The `openflash` binary currently reports that runtime execution is not yet
implemented; this is expected at the foundations stage.

## Development status

- [x] Repository and Rust workspace initialized
- [x] Modular crate architecture established
- [x] MIT license, CI workflow and documentation
- [ ] SWF parsing
- [ ] Rendering, timeline and ActionScript
- [ ] Windows/ActiveX integration
- [ ] IncrediMail compatibility
- [ ] General Flash compatibility

## Documentation

The project wiki is the central documentation and development-planning
location:

**[OpenFlash Wiki](https://github.com/scorpionlegend/OpenFlash/wiki)**

It contains the project overview, architecture notes, runtime component
documentation, development guidelines and the full
[development roadmap](https://github.com/scorpionlegend/OpenFlash/wiki/Development-Roadmap).

## Contributing

Read the
[Development Guidelines](https://github.com/scorpionlegend/OpenFlash/wiki/Development-Guidelines)
on the wiki before contributing. In short: keep the core platform-independent,
isolate Windows-specific code, add tests with every change, and do not claim
compatibility that has not been verified.

## License

OpenFlash is licensed under the [MIT License](LICENSE).
