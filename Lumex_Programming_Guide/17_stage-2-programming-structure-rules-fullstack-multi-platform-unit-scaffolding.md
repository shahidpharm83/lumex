# Stage 2: Programming Structure Rules & Fullstack Multi-Platform Unit Scaffolding

## 2.1 Purpose of Fullstack Granular Modular Unit Scaffolding

When scaffolding a Lumex project, the project generator creates a fullstack, granular, modular unit layout by default. Every domain concern - models, contracts, DB pools, reactive stores, UI components, 240Hz screens, server repositories/routes, embedded/IoT drivers, and custom targets under `others` (such as HarmonyOS) - is split into small, focused `.lumex` files. This guarantees strict isolation, clean public/import boundaries, zero-bloat tree-shaking, and rapid hot-reload patches.

## 2.2 Required Multi-Platform Matrix (Including `others` and HarmonyOS)

The canonical project keeps application code under `lib/` and platform entry files in the matching platform folder. Legacy `client/entries/` paths are not canonical.

| Target / Category | Entry File | Purpose & Customizability |
| --- | --- | --- |
| Android | android/android_main.lumex | 240Hz mobile/tablet/foldable UI runtime and Android lifecycle hook |
| iOS | ios/ios_main.lumex | 240Hz UI runtime and safe-area/haptic platform hook (no Xcode required) |
| Linux | linux/linux_main.lumex | Desktop/embedded Linux UI and service runtime |
| Windows | windows/windows_main.lumex | Windows desktop window and native runtime entry |
| macOS | macos/macos_main.lumex | macOS desktop window and runtime entry |
| Web (WASM) | web/web_main.lumex | Browser WASM/canvas/240Hz responsive runtime entry |
| Embedded / IoT | embedded/embedded_main.lumex | MCU/RTOS/GPIO/PWM/ADC/I2C/SPI/UART/BLE/MQTT with arenas and zero GC |
| HarmonyOS | harmonyos/harmonyos_main.lumex | HarmonyOS target entry and module configuration |
| others (Custom) | others/custom_target.lumex | User-extensible custom OS/device target slot and custom profile schema |

**Required shared roots:** `lib/main.lumex`, `lib/shared`, `lib/frontend`, `lib/backend`, `assets`, and `test`.

**Stages 3-6: Parser, Semantic/Lifetime Checker, MLIR/LLVM AOT Codegen and SDK CLI.** See the following stage chapters for the parser, checker, codegen, and SDK deliverables.
