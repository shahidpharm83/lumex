# Stage 5: MLIR/LLVM AOT Codegen and `--min-size` Tree-Shaking

Prunes unreachable functions and blocks (`--min-size`) and emits MLIR/LLVM IR or WASM for native execution. Codegen consumes the typed AST produced by Stage 4 and preserves the canonical indentation-based source mapping for diagnostics and debug information.

```bash
lumex build --target android --min-size --out build/android/app.apk
lumex build --target web --min-size --out build/web
```
