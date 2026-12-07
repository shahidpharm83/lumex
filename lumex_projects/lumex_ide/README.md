# Lumex IDE

A multi-target IDE built in Lumex with a VS Code-style workbench: compact
command bar and menus, activity rail, explorer, tabbed editor, assistant
sidebar, integrated terminal, and status bar.

- Root entry point: `main.lumex`
- IDE UI: `lib/frontend/screens/ide_screen.lumex`
- Event handlers: `lib/frontend/ide_controller.lumex`
- Frontend state, theme, and services: `lib/frontend/`
- Backend API modules: `lib/backend/`
- Shared models, contracts, validation, and security: `lib/shared/`
- Targets: Android, iOS, Windows, Linux, macOS, HarmonyOS, Embedded, and Web

## Frontend architecture

- `state/app_store.lumex` holds all IDE state (project, editor, search,
  tutorial, agent, database, emulator, SDK, cloud, diagnostics, theme).
- `theme/` defines color, typography, and per-platform theme tokens.
- `services/` provides API endpoint builders plus workspace, agent, emulator,
  cloud, database, tutorial, and diagnostics helpers.
- `ide_controller.lumex` implements every named UI event referenced by the
  screen (open/edit/save, search/replace, tutorial, build/run, terminal,
  devices/emulator, SDK manager, cloud, database, agent, and settings).
- The screen declares reusable `ui` components; the widget tree is split across
  `lib/frontend/widgets/ide/` and referenced from `ide_screen.lumex`.

The screen has a compact top command bar, menu and target rows; a vertical
activity rail and project explorer; a central Lumex editor with tabs and
editing tools; an AI/emulator sidebar; an integrated terminal; and a bottom
status bar. Additional UI modules for databases, SDKs, cloud, diagnostics, and
project setup remain under `lib/frontend/widgets/ide/panels/`.

## Backend endpoints

`lib/backend/server_main.lumex` exposes `backend_boot`, `backend_status`, and
`backend_route_table`. Route builders live under `lib/backend/routes/`:

- Health: `GET /api/health`, ready, version, platform health
- Build: `POST /api/compile`, `POST /api/run`, `POST /api/test`
- Agent: provider, key, model, prompt, usage
- Devices: detect, list, start, stop
- Database: connect, query, seed, backup
- Cloud: config, deploy, workflow, status
- Tutorial: list, run, quiz
- Diagnostics: diagnostics, format, security
- Workspace: list, read, write, search

Repositories (`item_repo`), services (`item_service`), middleware (`auth_mw`),
and config (`db_pool`, `json_util`) support the routes.

## Run

Initialize a modular multi-platform project from the SDK root:

```powershell
lumex init lumex_projects\lumex_ide --name lumex_ide
```

Render the IDE screen for Web (this also validates every widget against the
SDK contracts and watches project `.lumex` files for live reload):

```powershell
cargo run --manifest-path sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex_projects\lumex_ide\lumex.toml --platform web --serve --port 4174 --dark
```

Run the native Windows IDE with the same Lumex-source hot reload:

```powershell
cargo run --manifest-path sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex_projects\lumex_ide\lumex.toml --platform windows --run --dark
```

In the workbench, drag the Explorer/editor, editor/assistant, or terminal
splitter to resize its pane. Use the Explorer and AI activity buttons to
collapse or restore the sidebars, and the Terminal menu to toggle the bottom
panel. Web layout sizes and collapsed states persist in local storage.

The Windows renderer applies Fluent-inspired light/dark colors, Segoe UI
typography, neutral standard buttons, accent primary actions, and pointer
hover/pressed states, following the [Windows controls guidance](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/).
These controls are drawn by Lumex's Win32 renderer rather than hosted WinUI
controls.

Render a static Web bundle:

```powershell
cargo run --manifest-path sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex_projects\lumex_ide\lumex.toml --platform web --output build\web --dark
```

Render it for Windows:

```powershell
cargo run --manifest-path sdk-rust\ui-renderer\Cargo.toml --bin lumex-ui -- --manifest lumex_projects\lumex_ide\lumex.toml --platform windows --build --output sdk-rust\target\lumex-ide.exe --dark
```

## Notes

- Every widget node declares a `widgetId`; the renderer validates widget and
  property names against `sdk-rust/ui-renderer/src/sdk_widget_contracts.lxc`.
- Full project actions require a platform event host and the configured
  backend services; the screen dispatch names match the controller exactly.
- Native UI execution is currently implemented for Windows; Web is served by
  the renderer. Other manifest targets still need their platform UI runtime.
- The runtime frame budget is configured as `fps_cap = 240` in `lumex.toml`.
