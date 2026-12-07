# lumex_tutorial

Lumex Edition 2.0 multi-platform project (shared, frontend, backend + 8 targets).

- Entry: `lib/main.lumex`
- UI source: `lib/frontend/screens/widgets_screen.lumex`
- Home screen example: `lib/frontend/screens/home_screen.lumex`
- Catalog controls example: `lib/frontend/screens/controls_screen.lumex`
- Web UI: `cargo run --manifest-path ..\..\sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex.toml --platform web --serve`
- Run controls sample: `cargo run --manifest-path ..\..\sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --source lib\frontend\screens\controls_screen.lumex --platform web --serve`
- Build Web assets: use the same command with `--output build\web` instead of `--serve`
- Windows UI: `cargo run --manifest-path ..\..\sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex.toml --platform windows --run`
- Build Windows executable: `cargo run --manifest-path ..\..\sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex.toml --platform windows --build --output build\lumex_tutorial.exe`
- Check: `lumex check lib/main.lumex`
- Test: `lumex test`

Project configuration is centralized in `lumex.toml`; platform folders contain
`.lumex` entry modules rather than separate target manifests.

The shared UI runtime implements these Section 9 catalog widgets: `column`,
`row`, `wrap`, `stack`, `text`, `button`, `card`, `surface`, `padding`,
`center`, `divider`, and `spacer`. They use canonical indentation-based
`.lumex` syntax and are rendered by both Web and native Win32 adapters. The
`widgets_screen.lumex` demonstrates every widget family with a dedicated
renderer in both adapters: app-shell and layout wrappers, button variants,
text and selection controls, sliders, progress indicators, images, and icons.
The Web adapter uses semantic browser elements; the Windows adapter uses
control-specific native-style drawing. Windows input controls are display-only;
button events are forwarded to the registered event handler. The catalog is
scrollable in Web and uses the mouse wheel in the Windows window.
Widgets without a dedicated visual adapter still use a generic placeholder.
The other platform folders are scaffold targets and do not yet have native UI
adapters.
The Web and Win32 adapters share responsive card sizing, typography, and spacing
across small and large viewports; Win32 also handles per-monitor DPI changes.
The Web and Windows renderers, CLI, Web development server, and Windows app
packager live in `sdk-rust/ui-renderer`. The project manifest selects the UI
screen, and the renderer crate has no third-party dependencies. Edit the
`.lumex` source; the SDK generates browser assets and the Windows app executable.

Widget metadata uses indented `name: value` entries, event bindings use the same
form (for example `onTap: beginTutorial`), and named child areas use `slot name:`
blocks. Arrow-form event bindings may put their body on following indented lines;
the renderer preserves that body as event metadata but does not execute it. The
Web adapter forwards triggered bindings as `lumex-event` events;
Windows button events can be received with `run_with_event_handler`, while the
standalone CLI forwards them to Windows debug output. SDK contract validation
combines the Flutter-derived catalog with Section 9's universal mixin and the
registered family rules. `lumex-ui` validates screens against the generated
snapshot before serving or building; refresh it with
`cargo run --manifest-path ..\..\sdk-rust\Cargo.toml --bin export_ui_contracts`.
An SDK test checks the snapshot against the live catalog. Catalog widgets
with incomplete upstream property/event declarations accept additional dynamic
members until their exact schemas are cataloged. Widgets without a dedicated
visual adapter currently render through a generic placeholder; specialized Web
and Win32 renderers are still being expanded.
