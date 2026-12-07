# Section 3: Dual IDE Modes, Native Platform Rendering & Self-Contained Multi-Platform Builds

- **Dual IDE Execution Modes:** Supports Electron Desktop mode (.exe/.msi/pkg/AppImage or CLI shortcut with local file/path access and AI coding agent edits) AND Web Browser mode (localhost daemon bridge or cloud/SaaS workspace) sharing one React.js IDE shell.

- **Platform-Specific Rendering & Theming:** Resolves platform design tokens (radius, shadow, font weight, spacing), safe areas (safe_area_top/bottom), responsive breakpoints (view_width), gestures/haptics, and 240Hz frame pacing (~4166 us budget) across Android, iOS, Windows, Linux, macOS, HarmonyOS, Embedded/IoT, and Web.

## 3.1 Three-Layer Native UI Architecture

**Architectural flow:** Lumex Code ⟶ Rust UI Core ⟶ Platform Adapter. This separation is normative for the UI runtime because it balances reusable platform-neutral application code, deterministic high-performance shared rendering and layout services, and platform-specific native surfaces, input behavior, and visual conventions.

- **Layer 1 — Lumex UI Code:** Developers write platform-neutral declarative UI with constructs such as col, row, grid, box, and btn. Reactive data uses the current normative state and ordinary derived let bindings. Historical @state and $computed spellings are migration inputs only. The compiler/runtime lowers UI declarations into a lightweight widget graph and reactive dependency graph.

- **Layer 2 — Common Rust UI Core:**

  - **Layout Engine:** resolves sizes, constraints, positions, safe areas, responsive breakpoints, and single-screen, fold2, and fold3 hinge-aware layouts.

  - **Rendering Engine:** emits pixels or batched draw commands through Vello, Skia, or an equivalent GPU backend, with a deterministic software rasterizer for low-end targets and devices without a suitable GPU.

  - **Event and Reactive Dispatcher:** receives touch, mouse, keyboard, accessibility, resize, orientation, and fold-posture events and routes each event only to the affected node, state binding, or reactive dependency.

- **Layer 3 — Thin Platform Adapter:** supplies the target window or surface, graphics context, input bridge, accessibility bridge, lifecycle integration, text/font services where platform-specific handling is required, and native theme tokens. Target profiles include Android with Vulkan and Material conventions, iOS with Metal and Cupertino conventions, Windows with Direct3D and Fluent conventions, Linux with Wayland/X11 and GTK/desktop conventions, and Embedded/IoT with framebuffer or SPI output and a lightweight theme.

## 3.2 Theme and Rendering Decoupling

**Theme-driven look and feel:** A core widget such as btn shall not hardcode platform-specific shadows, corner radii, ripple behavior, typography weight, focus treatment, or motion. The active platform adapter and theme profile supply those tokens. The same Lumex UI declaration can therefore retain one semantic behavior while appearing familiar on Material, Cupertino, Fluent, Linux desktop, HarmonyOS, Web, and embedded targets.

**Graceful scaling to Embedded/IoT:** Where GPU acceleration is unavailable or unjustified, the runtime shall select a software renderer, framebuffer/SPI presentation path, reduced animation profile, constrained cache policy, and minimal theme. The capability matrix shall document supported color depth, resolution, memory budget, input method, text stack, animation level, and unsupported effects for each embedded target.

## 3.3 Runtime Boundary and Text Requirements

**FFI and bridge overhead:** Lumex logic compiled through LLVM, the Rust UI Core, and each Platform Adapter shall avoid unnecessary per-node, per-property, or per-draw cross-boundary calls. The runtime shall use versioned ABI-safe structures, batched draw lists, retained scene diffs, dirty-region updates, and bounded event queues. Frame submission, input dispatch, accessibility updates, and platform service calls shall expose measurable queue depth, latency, dropped-event, and frame-budget diagnostics.

**Text and font shaping:** Font discovery, fallback, loading, shaping, line breaking, bidi processing, grapheme segmentation, glyph caching, and measurement shall be explicitly owned by a common text layer with adapter hooks for platform fonts. The implementation shall support complex Unicode scripts, including Bangla, Arabic, Devanagari, CJK, emoji sequences, combining marks, and right-to-left text. Layout measurement and rendered glyph output must use the same shaping result to prevent clipping, cursor drift, inconsistent wrapping, and broken fold-aware layouts.

**Conformance requirements:** The SDK shall include cross-platform golden tests for Latin and complex scripts, font-fallback tests, bidi and grapheme tests, fold2/fold3 layout tests, software-versus-GPU rendering comparisons, event-routing tests, ABI compatibility tests, and performance tests that verify batching and frame pacing at the target refresh rate.

- **Self-Contained Multi-Platform Build & Emulator:** The Rust-built Lumex SDK bundles its own compiler, --min-size tree-shaker, target packagers (pkg_apk, pkg_xcframework, pkg_web_bundle, desktop/HarmonyOS/IoT emitters), and multi-platform emulator profiles so developers do not need to install Android Studio, JDK, Android Platform Tools, or Xcode for daily coding, simulation, and target builds (noting OS-level release signing rules where applicable).
