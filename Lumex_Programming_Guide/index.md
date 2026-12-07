# Lumex Programming Guide — Master Index

Edition 2.0 Alignment · chapterwise Markdown conversion of `Lumex_Programming_Guide_FN_Syntax_Updated.docx`.

**Canonical baseline:** see [DECISIONS.md](DECISIONS.md) for the confirmed indentation-only 4-space profile, legacy-to-canonical alias table, compiler-core compatibility matrix, and editorial rules used throughout this guide. Examples label target-profile extensions such as `Result`/`?`, named arguments, `..=`, indentation `match`, and method-style helpers; [§5](DECISIONS.md#5-compiler-core-compatibility-matrix) lists the current Rust core equivalents.

## Chapters

1. [Preface](00_preface.md)

2. [Publication and Learning Package Structure](01_publication-and-learning-package-structure.md)
   - [Student Volumes](01_publication-and-learning-package-structure.md#student-volumes)
   - [Function Adventure Book](01_publication-and-learning-package-structure.md#function-adventure-book)
   - [Teacher and Parent Guide](01_publication-and-learning-package-structure.md#teacher-and-parent-guide)
   - [Required Quiz After Every Lesson](01_publication-and-learning-package-structure.md#required-quiz-after-every-lesson)
   - [Progress Tracking After Each Lesson](01_publication-and-learning-package-structure.md#progress-tracking-after-each-lesson)
   - [Consistency Rule Across All Five Books](01_publication-and-learning-package-structure.md#consistency-rule-across-all-five-books)

3. [Executive Summary and Technical Review Status](02_executive-summary-and-technical-review-status.md)

4. [Edition 2.0 Core Language Profile](03_edition-20-core-language-profile.md)

5. [Section 1: Clean Indentation Grammar & 80-Character AST Formatter (lumex fmt)](04_section-1-clean-indentation-grammar-80-character-ast-formatter-lumex-fmt.md)
   - [1.1 Core Syntax & Indentation Grammar Specification (For Rust Lexer/Parser)](04_section-1-clean-indentation-grammar-80-character-ast-formatter-lumex-fmt.md#11-core-syntax-indentation-grammar-specification-for-rust-lexerparser)
   - [1.2 Auto-Formatter Rules (`lumex fmt` on Save)](04_section-1-clean-indentation-grammar-80-character-ast-formatter-lumex-fmt.md#12-auto-formatter-rules-lumex-fmt-on-save)

6. [Section 2: Flutter-Style Project Scaffolding (lib/shared, lib/frontend, lib/backend + 8 Platforms)](05_section-2-flutter-style-project-scaffolding-libshared-libfrontend-libbackend-8.md)

7. [Section 3: Dual IDE Modes, Native Platform Rendering & Self-Contained Multi-Platform Builds](06_section-3-dual-ide-modes-native-platform-rendering-self-contained-multi.md)
   - [3.1 Three-Layer Native UI Architecture](06_section-3-dual-ide-modes-native-platform-rendering-self-contained-multi.md#31-three-layer-native-ui-architecture)
   - [3.2 Theme and Rendering Decoupling](06_section-3-dual-ide-modes-native-platform-rendering-self-contained-multi.md#32-theme-and-rendering-decoupling)
   - [3.3 Runtime Boundary and Text Requirements](06_section-3-dual-ide-modes-native-platform-rendering-self-contained-multi.md#33-runtime-boundary-and-text-requirements)

8. [Section 4: Step-by-Step Interactive Curriculum, Live Playground & LSP Context Menu Quick-Fixes](07_section-4-step-by-step-interactive-curriculum-live-playground-lsp-context-menu.md)

9. [Section 5: Complete Updated 600-Keyword Standard Library & Runtime Reference (001–600)](08_section-5-complete-updated-600-keyword-standard-library-runtime-reference-001600.md)

10. [Section 6: AGI-First Adaptive UI, Scientific Computing, Microservices, Game Engine & OS Primitives (v11 Consolidated Expansion)](09_section-6-agi-first-adaptive-ui-scientific-computing-microservices-game-engine.md)
   - [6.1 AGI-First Adaptive UI Example (.lumex)](09_section-6-agi-first-adaptive-ui-scientific-computing-microservices-game-engine.md#61-agi-first-adaptive-ui-example-lumex)

11. [Section 7: Extended 600-Keyword Standard Library & Runtime Reference (601–1200)](10_section-7-extended-600-keyword-standard-library-runtime-reference-6011200.md)

12. [Section 8: Consolidated Adaptive AGI UI, Foldable, Quantum and Widget Contract](11_section-8-consolidated-adaptive-agi-ui-foldable-quantum-and-widget-contract.md)
   - [Documents reviewed and consolidated](11_section-8-consolidated-adaptive-agi-ui-foldable-quantum-and-widget-contract.md#documents-reviewed-and-consolidated)

13. [Section 9: Complete Adaptive AGI UI and Quantum Widget/API Catalog](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md)
   - [1. Universal Adaptive, AGI, Fluidity, Color Grading, Motion & Multi-Fold Contract](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#1-universal-adaptive-agi-fluidity-color-grading-motion-multi-fold-contract)
   - [2. Layout, Dual/Triple Fold, Slivers, Modifiers & Extended Layout Widgets](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#2-layout-dualtriple-fold-slivers-modifiers-extended-layout-widgets)
   - [3. Typography, Media, Charts, Code, Documents & Display Widgets](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#3-typography-media-charts-code-documents-display-widgets)
   - [4. Form, Input, Selection, Picker & Gesture Widgets](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#4-form-input-selection-picker-gesture-widgets)
   - [5. Animation, Fluidity, Color Grading, Shaders & Sophisticated Motion Widgets](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#5-animation-fluidity-color-grading-shaders-sophisticated-motion-widgets)
   - [6. Navigation, Data Views, Overlays, Feedback, AGI & Quantum Visual Widgets](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#6-navigation-data-views-overlays-feedback-agi-quantum-visual-widgets)
   - [7. Quantum Computing UI Functions, Keywords & Keywords (Detailed with Usage Examples)](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#7-quantum-computing-ui-functions-keywords-keywords-detailed-with-usage-examples)
   - [8. Comprehensive Keyword Catalog (677 Keywords with Detailed Usage Examples)](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#8-comprehensive-keyword-catalog-677-keywords-with-detailed-usage-examples)
   - [9. Lumex Programming Language Syntax, Keywords, Types & SDK Specification](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#9-lumex-programming-language-syntax-keywords-types-sdk-specification)
   - [10. Master Summary Matrix (192+ Widgets, 677 Keywords, Quantum Functions & Lumex SDK)](12_section-9-complete-adaptive-agi-ui-and-quantum-widgetapi-catalog.md#10-master-summary-matrix-192-widgets-677-keywords-quantum-functions-lumex-sdk)

14. [Section 10: Normative Lumex Syntax Profile](13_section-10-normative-lumex-syntax-profile.md)
   - [10.1 Updated Full-Stack E-Commerce Reference](13_section-10-normative-lumex-syntax-profile.md#101-updated-full-stack-e-commerce-reference)

15. [Section 11: Legacy-to-Current Migration Map](14_section-11-legacy-to-current-migration-map.md)

16. [Appendix A: Complete Rust SDK and 600-Keyword Reference](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md)
   - [0.1 Why Rust Is Chosen to Implement the Lumex SDK for Highest Performance](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#01-why-rust-is-chosen-to-implement-the-lumex-sdk-for-highest-performance)
   - [0.2 Clear Separation: Rust SDK Toolchain vs. .lumex Language Programs](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#02-clear-separation-rust-sdk-toolchain-vs-lumex-language-programs)
   - [T.1 Core Language Function Types (Pure, Void/Guard, Recursive, Closure, Higher-Order & Async)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#t1-core-language-function-types-pure-voidguard-recursive-closure-higher-order-async)
   - [T.2 Fullstack Backend Functions (DB/ORM, Transactions, HTTP/REST, WebSocket, Cache, Auth & Job Queue)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#t2-fullstack-backend-functions-dborm-transactions-httprest-websocket-cache-auth-job-queue)
   - [T.3 Artificial Intelligence & ML Functions (Tensors, Embeddings, Vector Search, RAG & Local Inference)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#t3-artificial-intelligence-ml-functions-tensors-embeddings-vector-search-rag-local-inference)
   - [T.4 Multi-Platform & Security Functions (Android, iOS, Linux, Windows, macOS, Web, IoT, HarmonyOS/'others' & Crypto)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#t4-multi-platform-security-functions-android-ios-linux-windows-macos-web-iot-harmonyosothers-crypto)
   - [B.1 Detailed State Management (Surpassing BLoC with Minimal Code)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#b1-detailed-state-management-surpassing-bloc-with-minimal-code)
   - [B.2 High-Performance Concurrency & Low-Resource GC-Free Runtime](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#b2-high-performance-concurrency-low-resource-gc-free-runtime)
   - [B.3 Strong Encryption & Defense-in-Depth Security](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#b3-strong-encryption-defense-in-depth-security)
   - [B.4 Native Platform Feel, 240Hz Refresh Rate & Adaptive UI](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#b4-native-platform-feel-240hz-refresh-rate-adaptive-ui)
   - [A.1 Complete All-in-One Rust-Built Lumex SDK (Lexer, Parser, Compiler, Runtime, LSP, CLI & IDE)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#a1-complete-all-in-one-rust-built-lumex-sdk-lexer-parser-compiler-runtime-lsp-cli-ide)
   - [A.2 Cross-Host Multi-Platform Emulator (Windows, Linux, macOS Hosts -> All Targets)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#a2-cross-host-multi-platform-emulator-windows-linux-macos-hosts-all-targets)
   - [A.3 Built-in Multilingual Tutorial Hub (Bangla, English, Spanish, Arabic, Hindi, Mandarin, Japanese & More)](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#a3-built-in-multilingual-tutorial-hub-bangla-english-spanish-arabic-hindi-mandarin-japanese-more)
   - [A.4 AI Coding Agent Chat UI, Voice Programming/Commands & Instant SDK Grounding](15_appendix-a-complete-rust-sdk-and-600-keyword-reference.md#a4-ai-coding-agent-chat-ui-voice-programmingcommands-instant-sdk-grounding)

17. [Stage 1: Core Keywords & All 600 Standard/Built-in Keywords (001 to 600)](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md)
   - [1.1 Core Reserved Keywords & Structural Primitives](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#11-core-reserved-keywords-structural-primitives)
   - [1.2 All 600 Standard/Built-in Keywords (30 Categories x 20 Keywords)](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#12-all-600-standardbuilt-in-keywords-30-categories-x-20-keywords)
   - [001–020: Core Runtime, Memory & Diagnostics](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#001020-core-runtime-memory-diagnostics)
   - [021–040: String, Text & Byte / Buffer Operations](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#021040-string-text-byte-buffer-operations)
   - [041–060: Collections, Maps & Data Structures](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#041060-collections-maps-data-structures)
   - [061–080: Concurrency, Sync, Channels & Timers](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#061080-concurrency-sync-channels-timers)
   - [081–100: Database, ORM, Pool & Migrations](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#081100-database-orm-pool-migrations)
   - [101–120: Networking, HTTP, WebSocket & API](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#101120-networking-http-websocket-api)
   - [121–140: Filesystem, Storage & Serialization](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#121140-filesystem-storage-serialization)
   - [141–160: UI Layout, Widgets, Input & 240Hz Animation](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#141160-ui-layout-widgets-input-240hz-animation)
   - [161–180: Security, Crypto, Auth & Validation](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#161180-security-crypto-auth-validation)
   - [181–200: Math, GPU / Compute & SDK / CLI Helpers](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#181200-math-gpu-compute-sdk-cli-helpers)
   - [201–220: Date, Time, Calendar & Scheduling](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#201220-date-time-calendar-scheduling)
   - [221–240: Device, Sensors, OS & Platform Capabilities](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#221240-device-sensors-os-platform-capabilities)
   - [241–260: State, Reactive Signals & Store Utilities](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#241260-state-reactive-signals-store-utilities)
   - [261–280: Advanced ORM, Query Builders & Schema Tools](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#261280-advanced-orm-query-builders-schema-tools)
   - [281–300: Web API, Routing, Middleware & Server Runtime](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#281300-web-api-routing-middleware-server-runtime)
   - [301–320: UI Styling, Typography, Accessibility & Gestures](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#301320-ui-styling-typography-accessibility-gestures)
   - [321–340: Audio, Media, Image & Camera / Stream](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#321340-audio-media-image-camera-stream)
   - [341–360: AI / ML, Tensor, Vector & Numerics](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#341360-ai-ml-tensor-vector-numerics)
   - [361–380: Compiler, AST, Parser & LSP Internals](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#361380-compiler-ast-parser-lsp-internals)
   - [381–400: Testing, Benchmarking, Telemetry & Packaging](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#381400-testing-benchmarking-telemetry-packaging)
   - [401–420: Bitwise, Numeric & Linear Algebra Helpers](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#401420-bitwise-numeric-linear-algebra-helpers)
   - [421–440: Cache, Queue, PubSub & Messaging](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#421440-cache-queue-pubsub-messaging)
   - [441–460: Offline Sync, Conflict Resolution & Storage](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#441460-offline-sync-conflict-resolution-storage)
   - [461–480: Validation, Schema, Parsing & Formatting](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#461480-validation-schema-parsing-formatting)
   - [481–500: UI Navigation, Forms, Tables & Dialogs](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#481500-ui-navigation-forms-tables-dialogs)
   - [501–520: Graphics, Shaders, 240Hz Pipeline & Compositor](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#501520-graphics-shaders-240hz-pipeline-compositor)
   - [521–540: Auth, RBAC, Session & Audit Security](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#521540-auth-rbac-session-audit-security)
   - [541–560: Micro / Embedded / IoT & Resource-Constrained Mode](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#541560-micro-embedded-iot-resource-constrained-mode)
   - [561–580: i18n, Localization, Search & Indexing](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#561580-i18n-localization-search-indexing)
   - [581–600: IDE, Project Scaffolding, Plugin & Release Tools](16_stage-1-core-keywords-all-600-standardbuilt-in-keywords-001-to-600.md#581600-ide-project-scaffolding-plugin-release-tools)

18. [Stage 2: Programming Structure Rules & Fullstack Multi-Platform Unit Scaffolding](17_stage-2-programming-structure-rules-fullstack-multi-platform-unit-scaffolding.md)
   - [2.1 Purpose of Fullstack Granular Modular Unit Scaffolding](17_stage-2-programming-structure-rules-fullstack-multi-platform-unit-scaffolding.md#21-purpose-of-fullstack-granular-modular-unit-scaffolding)
   - [2.2 Required Multi-Platform Matrix (Including 'others' & HarmonyOS)](17_stage-2-programming-structure-rules-fullstack-multi-platform-unit-scaffolding.md#22-required-multi-platform-matrix-including-others-harmonyos)

19. [Stage 3 (AST & Recursive Descent Parser): Parses .lumex tokens into structured LxFileAst nodes, validates structural ordering (module/import declarations, public visibility), and emits IDE/LSP diagnostics.](18_stage-3-ast-recursive-descent-parser-parses-lumex-tokens-into-structured.md)
   - [Stage 4: Semantic, Type and GC-Free Ownership/Lifetime Checker](18_stage-3-ast-recursive-descent-parser-parses-lumex-tokens-into-structured.md#stage-4-semantic-type-and-gc-free-ownershiplifetime-checker)

20. [Stage 5 (MLIR/LLVM AOT Codegen & --min-size Tree-Shaking): Prunes unreachable functions/blocks (--min-size) and emits MLIR/LLVM IR or WASM for native execution.](19_stage-5-mlirllvm-aot-codegen-min-size-tree-shaking-prunes-unreachable.md)

21. [Stage 6 (Complete SDK, IDE, 240Hz Emulator, Multilingual Tutorials & Voice AI Agent): Delivers one-install Rust-built SDK + IDE + multi-tab terminal + dockable emulator (Windows/Linux/macOS hosts -> iOS, Android, Linux, Windows, macOS, Web, IoT, HarmonyOS & 'others') + translated tutorials + voice/chat AI coding agent.](20_stage-6-complete-sdk-ide-240hz-emulator-multilingual-tutorials-voice-ai-agent.md)

22. [Appendix B: Foundational Language Learning Guide](21_appendix-b-foundational-language-learning-guide.md)
   - [1. Keywords & Lexical Tokens](21_appendix-b-foundational-language-learning-guide.md#1-keywords-lexical-tokens)
   - [2. Variables & Data Types](21_appendix-b-foundational-language-learning-guide.md#2-variables-data-types)
   - [2.1 Primitive, Collection & Result Types](21_appendix-b-foundational-language-learning-guide.md#21-primitive-collection-result-types)
   - [3. Logical Expressions & Operators](21_appendix-b-foundational-language-learning-guide.md#3-logical-expressions-operators)
   - [4. Functions (fn)](21_appendix-b-foundational-language-learning-guide.md#4-functions-fn)
   - [5. Classes & Objects](21_appendix-b-foundational-language-learning-guide.md#5-classes-objects)
   - [6. Loops (while, for) & Pattern Matching (match)](21_appendix-b-foundational-language-learning-guide.md#6-loops-while-for-pattern-matching-match)
   - [7. State Management (store, state, action, reduce) & Transactions (tx)](21_appendix-b-foundational-language-learning-guide.md#7-state-management-store-state-action-reduce-transactions-tx)
   - [8. Complete End-to-End Lumex Example](21_appendix-b-foundational-language-learning-guide.md#8-complete-end-to-end-lumex-example)

23. [Appendix C: Level 1 - Core & Memory Foundations (26-Lesson v2 Alignment and Expanded Examples)](22_appendix-c-level-1-core-memory-foundations-26-lesson-v2-alignment-and-expanded.md)
   - [C.1 Comparison Summary](22_appendix-c-level-1-core-memory-foundations-26-lesson-v2-alignment-and-expanded.md#c1-comparison-summary)
   - [C.2 Expanded Lesson Examples](22_appendix-c-level-1-core-memory-foundations-26-lesson-v2-alignment-and-expanded.md#c2-expanded-lesson-examples)
   - [C.3 Level 1 Completion Criteria](22_appendix-c-level-1-core-memory-foundations-26-lesson-v2-alignment-and-expanded.md#c3-level-1-completion-criteria)

24. [Appendix D: Learn Lumex in One Week - Complete Beginner Tutorial](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md)
   - [Day 1 - Meet Lumex and Make the Computer Speak](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-1-meet-lumex-and-make-the-computer-speak)
   - [Day 2 - Put Information in Boxes: Variables and Types](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-2-put-information-in-boxes-variables-and-types)
   - [Day 3 - Let the Program Choose: if, else, and match](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-3-let-the-program-choose-if-else-and-match)
   - [Day 4 - Repeat Work with Loops](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-4-repeat-work-with-loops)
   - [Day 5 - Keep Groups of Things: Lists, Sets, and Maps](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-5-keep-groups-of-things-lists-sets-and-maps)
   - [Day 6 - Build Reusable Helpers with fn Functions](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-6-build-reusable-helpers-with-fn-functions)
   - [Day 7 - Debug, Test, and Build a Mini Project](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#day-7-debug-test-and-build-a-mini-project)
   - [One-Week Completion Checklist](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#one-week-completion-checklist)
   - [Simple Teacher or Parent Guide](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#simple-teacher-or-parent-guide)
   - [Seven-Day Review Questions](23_appendix-d-learn-lumex-in-one-week-complete-beginner-tutorial.md#seven-day-review-questions)

25. [Appendix E: Complete 84-Lesson Lumex Detailed Tutorial](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md)
   - [Module 1: Setup and First Programs (Lessons 1-7)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-1-setup-and-first-programs-lessons-1-7)
   - [Module 2: Values and Types (Lessons 8-14)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-2-values-and-types-lessons-8-14)
   - [Module 3: Operators and Decisions (Lessons 15-21)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-3-operators-and-decisions-lessons-15-21)
   - [Module 4: Repetition and Iteration (Lessons 22-28)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-4-repetition-and-iteration-lessons-22-28)
   - [Module 5: Collections (Lessons 29-35)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-5-collections-lessons-29-35)
   - [Module 6: Functions and Modules (Lessons 36-42)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-6-functions-and-modules-lessons-36-42)
   - [Module 7: Errors, Nullable Values, and Testing (Lessons 43-49)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-7-errors-nullable-values-and-testing-lessons-43-49)
   - [Module 8: Data Modeling and Object-Oriented Features (Lessons 50-56)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-8-data-modeling-and-object-oriented-features-lessons-50-56)
   - [Module 9: Files, JSON, Databases, and Networking (Lessons 57-63)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-9-files-json-databases-and-networking-lessons-57-63)
   - [Module 10: Concurrency, Performance, and Safety (Lessons 64-70)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-10-concurrency-performance-and-safety-lessons-64-70)
   - [Module 11: UI, Services, and Multi-Platform Applications (Lessons 71-77)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-11-ui-services-and-multi-platform-applications-lessons-71-77)
   - [Module 12: Architecture, Security, Delivery, and Capstone (Lessons 78-84)](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#module-12-architecture-security-delivery-and-capstone-lessons-78-84)
   - [84-Lesson Completion Method](24_appendix-e-complete-84-lesson-lumex-detailed-tutorial.md#84-lesson-completion-method)

---

Total chapters: 25
