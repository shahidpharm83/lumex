# Stage 6 (Complete SDK, IDE, 240Hz Emulator, Multilingual Tutorials & Voice AI Agent): Delivers one-install Rust-built SDK + IDE + multi-tab terminal + dockable emulator (Windows/Linux/macOS hosts -> iOS, Android, Linux, Windows, macOS, Web, IoT, HarmonyOS & 'others') + translated tutorials + voice/chat AI coding agent.

```bash
# Initialize fullstack multi-platform Lumex (.lumex) project with Rust-built SDK, IDE, tutorials & voice AI agent
lumex init my_fullstack_app --template fullstack-multiplatform --with-others harmonyos
cd my_fullstack_app

# Check .lumex code, run 240Hz emulator across targets, build minimal (--min-size) & open IDE
lumex check --strict-modular
lumex sim --profile android_6_7 --fps 240 --hot-reload --profiler
lumex sim --profile others --custom-target harmonyos --fps 240 --hot-reload
lumex build --target android --min-size --out build/android/app.apk
lumex build --target others --custom-target harmonyos --min-size --out build/others/harmonyos_pkg
lumex ide .
```
