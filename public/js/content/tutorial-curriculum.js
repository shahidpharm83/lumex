const ct = (t, s) => ({ t, s });
const LUMEX_CURRICULUM = [
    { n:1, name:'Core & Memory Foundations', short:'Core', icon:'fa-microchip', accent:'text-emerald-400', topics:[
        ct('Lumex HOME & Intro · hybrid architecture', 'AOT native compilation, JIT hot reload for UI, and WebAssembly or QASM targets.'),
        ct('Lumex Get Started · lumexup toolchain', 'Cross-compile from one machine to Android, iOS, HarmonyOS, Web and bare-metal microcontrollers.'),
        ct('Lumex Syntax, Output & Comments', 'Clean C-inspired syntax, /// doc generation and structured logging.'),
        ct('Lumex Variables, final, const & Constants', 'Compile-time const for embedded ROM and runtime final for thread safety.'),
        ct('Lumex Data Types, Numbers & Type Conversion', 'Arbitrary precision, fixed-point DSP, IEEE-754 floats and explicit conversion.'),
        ct('Lumex Operators · arithmetic to cascade', 'Vector and matrix overloads for CAD and physics plus fluent .. cascade syntax.'),
        ct('Lumex Booleans, Null Safety & late', 'Compile-time null guarantees for kernels, apps and devices.'),
        ct('Lumex Control Flow · if, match, switch, loops', 'Exhaustive pattern matching for state machines and hardware interrupts.'),
        ct('Lumex Strings, Interpolation & Methods', 'UTF-8 zero-copy slices for parsers and heap strings for localization.'),
        ct('Lumex Scope, Ownership & Borrowing', 'Deterministic memory without GC pauses, with optional Arc for rapid UI work.')
    ]},
    { n:2, name:'Data Structures & Collections', short:'Data', icon:'fa-boxes-stacked', accent:'text-sky-400', topics:[
        ct('Contiguous & Low-Level Structures', 'Arrays, vectors, structs, tuples, cache-aligned enums and algebraic payloads.'),
        ct('High-Level Dynamic Collections', 'Lists, sets, maps and SIMD-accelerated hashing with built-in CRUD.'),
        ct('Collection Access & Change', 'Read, insert, update and remove values with checked boundaries.'),
        ct('Loop Lists and Maps', 'Iterate ordered and keyed data in cache-friendly or reactive form.'),
        ct('Declarative Collection if/for', 'Inline conditional and loop builders for UI trees and JSON payloads.'),
        ct('Spread Operator & Declarative Payloads', 'Compose widget children and data structures without manual copying.')
    ]},
    { n:3, name:'Functions', short:'Functions', icon:'fa-function', accent:'text-indigo-300', topics:[
        ct('Parameters, Named Parameters & Return Values', 'Self-documenting arguments and defaults for widgets and engine configs.'),
        ct('Arrow Functions & Anonymous Functions', 'Short function values for callbacks and high-level reactive code.'),
        ct('Closures with move and borrow', 'Capture environment variables safely for handlers and worker threads.'),
        ct('Recursion & Tail-Call Optimization', 'Stack-safe traversal for scene graphs, CAD trees and compiler ASTs.')
    ]},
    { n:4, name:'Classes & Object-Oriented Architecture', short:'OOP', icon:'fa-cubes', accent:'text-amber-300', topics:[
        ct('Classes, Objects & Constructors', 'Default, named and factory construction for modular app codebases.'),
        ct('Factory Constructors & Cached Instances', 'Return cached, platform-specific or deserialized objects.'),
        ct('Getters, Setters & Static Members', 'Computed properties for reactive bindings and engine registries.'),
        ct('Inheritance, Interfaces & Mixins', 'Multiple-behavior composition for ECS and shared UI behavior.'),
        ct('Extension Methods & Generics', 'Monomorphized generics that extend built-in and third-party types.')
    ]},
    { n:5, name:'3 Modern Language Features', short:'Modern', icon:'fa-wand-magic-sparkles', accent:'text-fuchsia-300', topics:[
        ct('Records & Patterns', 'Lightweight value types and structural destructuring for API responses.'),
        ct('Deep Structural Destructuring', 'Pull nested fields from physics collisions and payloads.'),
        ct('Switch Expressions', 'Concise value-returning conditional logic.'),
        ct('Sealed Classes & Class Modifiers', 'base, final, interface and mixin boundaries for large teams.')
    ]},
    { n:6, name:'Errors & Resilience', short:'Errors', icon:'fa-shield-heart', accent:'text-rose-300', topics:[
        ct('Exceptions, Result<T, E> & Custom Exceptions', 'Zero-overhead results for systems code interoperable with try/catch.'),
        ct('Zero-Overhead Result for Embedded', 'Recoverable errors without stack unwinding in kernels and firmware.'),
        ct('try/catch for App and Web Logic', 'High-level recovery for network failures and user input.')
    ]},
    { n:7, name:'Async, Concurrency & State Management', short:'Async', icon:'fa-diagram-project', accent:'text-cyan-300', topics:[
        ct('Async Intro, Futures & async/await', 'Stackless coroutines for millions of microservice or UI tasks.'),
        ct('Streams & Reactive Pipelines', 'WebSockets, sensor telemetry, media buffers and input events.'),
        ct('Isolates & Actor-Model Parallelism', 'Multi-threaded work without shared-memory data races.'),
        ct('Lock-Free Atomics', 'Low-level synchronization for engine threads.'),
        ct('State Management with Signals', 'Unidirectional state containers that synchronize every UI target.')
    ]},
    { n:8, name:'Core Libraries', short:'Libraries', icon:'fa-book', accent:'text-lime-300', topics:[
        ct('Imports, Packages & FFI', 'lumex pkg with C, C++ and Rust bindings out of the box.'),
        ct('Math & Linear Algebra', 'SIMD math for vectors, matrices, DSP and scientific code.'),
        ct('Dates, JSON & RegExp', 'Zero-copy serialization, date handling and pattern matching.'),
        ct('User Input & Files', 'Asynchronous file I/O and guarded input handling.'),
        ct('Testing, Widget Tests & Benchmarks', 'Unit, widget and benchmark testing built into the toolchain.')
    ]},
    { n:9, name:'Universal Platform & UI Engine', short:'Platform', icon:'fa-globe', accent:'text-teal-300', topics:[
        ct('Adaptive Native Rendering Engine', 'Material, Cupertino, Fluent, GTK, ArkUI and DOM/WebGPU from one codebase.'),
        ct('Platform Channels & Zero-Cost FFI', 'Kotlin, Swift, Win32, ArkTS and C ABI without serialization overhead.'),
        ct('Embedded & Bare-Metal no_std', 'Runtime stripped to kilobytes for Cortex-M, RISC-V, ESP32 and RTOS.'),
        ct('CLI & TUI Framework', 'Immediate-mode terminal UI, ANSI styling and argument parsing.')
    ]},
    { n:10, name:'Specialized Domain Engines', short:'Domains', icon:'fa-layer-group', accent:'text-orange-300', topics:[
        ct('Systems, OS & Database Engine Development', 'Unsafe blocks, custom allocators, SIMD, io_uring and B-Tree or LSM storage.'),
        ct('Game Engine, CAD & AR/VR', 'ECS, Vulkan/Metal/DX12/WebGPU, B-Rep/NURBS and OpenXR tracking.'),
        ct('Backend, Microservices & Cloud', 'HTTP/3, gRPC and GraphQL as tiny binaries or WebAssembly edge workers.'),
        ct('AI, ML & Scientific Computing', 'N-dimensional tensors, autograd, GPU shaders and LAPACK/BLAS.'),
        ct('Quantum Computing · lumex.quantum', 'Circuits, local qubit simulation and OpenQASM or QIR transpilation.')
    ]},
    { n:11, name:'Universal Declarative UI Framework', short:'UI', icon:'fa-palette', accent:'text-pink-300', topics:[
        ct('Widget, Element & RenderObject Trees', 'Immutable widget configs and diffed layers for 120fps plus rendering.'),
        ct('Platform-Adaptive Engine · LumexAdaptive', 'Native physics and component behavior per platform from one tree.'),
        ct('Custom Shaders & Canvas · LumexPainter', 'Fragment shaders, 2D/3D paths and offscreen GPU layers.'),
        ct('Layout & Structural Widgets', 'Containers, flex, grid, scrollables, breakpoints and SplitView.'),
        ct('Application Shell & Navigation', 'LumexApp, Scaffold, bars, routing, deep links and Hero transitions.'),
        ct('Input, Forms & Selection Controls', 'Buttons, text inputs, pickers, sliders, forms and validation.'),
        ct('Display, Typography & Media', 'Rich text, Markdown, images, SVG, Lottie, video, charts and 3D viewers.'),
        ct('Feedback, Overlays & Dialogs', 'Dialogs, sheets, snackbars, chips, badges and loaders.'),
        ct('Gestures & Animations', 'Gesture detectors, physics simulation and implicit or explicit animation.'),
        ct('TUI & Spatial Widgets', 'TerminalScaffold, CommandPalette, SpatialWindow and GazeButton.'),
        ct('LumexColors & LumexTheme', 'sRGB, Display-P3, OKLCH, tonal swatches, semantic roles and seeded themes.'),
        ct('LumexIcons & Icon Variants', '4,000+ tree-shakeable icons in rounded, outlined, sharp, filled and duotone styles.')
    ]},
    { n:12, name:'Certification, Compiler & Practice', short:'Mastery', icon:'fa-graduation-cap', accent:'text-violet-300', topics:[
        ct('Lumex Compiler · lumexc', 'Flags, cross targets, LLVM/Cranelift passes and WebAssembly bundling.'),
        ct('Examples & Practice Problems', 'Cross-platform app, mini KV database, neural net and Bell-state templates.'),
        ct('Exercises & Certificate', 'Interactive challenges and capstone assessments.'),
        ct('Capstone · Systems Engineering', 'Prove ownership, memory, kernels and low-level domain mastery.'),
        ct('Capstone · Universal App Development', 'Prove adaptive UI, cross-platform build and state mastery.')
    ]}
];

function curriculumCode(section, topic, index) {
    const label = String(topic.t).replace(/"/g, '\\"');
    const short = String(section.short).toLowerCase();
    const number = String(index + 1).padStart(2, '0');
    if (section.n === 11) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s11_${number}.lumex\nfn main() -> Void {\n  print(Text(\"${label}\"))\n  print(Button(\"Live ${short} preview\"))\n  print(Icon(Icons.home))\n}`;
    }
    if (section.n === 10) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s10_${number}.lumex\nfn main() -> Void {\n  let cost = frame_time_us()\n  print(\"${label}\")\n  print(\"Measured frame \" + str(cost))\n}`;
    }
    if (section.n === 9) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s09_${number}.lumex\nfn main() -> Void {\n  let host: String = platform_name()\n  print(\"${label}\")\n  print(\"Native host \" + host)\n}`;
    }
    if (section.n === 8) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s08_${number}.lumex\nfn main() -> Void {\n  let root: Float = math_sqrt(16.0)\n  let text: String = str_trim(\"  Lumex  \")\n  print(text + \" ${short} \" + str(4))\n}`;
    }
    if (section.n === 7) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s07_${number}.lumex\nfn main() -> Void {\n  let channel = chan_new(2)\n  chan_send(channel, \"done\")\n  let result = chan_recv(channel)\n  ui_commit(result)\n  print(\"${label}\")\n  print(result)\n}`;
    }
    if (section.n === 6) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s06_${number}.lumex\nfn guarded(value: String) -> Void {\n  if str_len(value) < 1 {\n    log_warn(\"empty value\")\n    return\n  }\n  print(value)\n}\n\nfn main() -> Void {\n  print(\"${label}\")\n  guarded(\"recovered\")\n}`;
    }
    if (section.n === 5) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s05_${number}.lumex\nfn main() -> Void {\n  let id: Int = 1\n  let label: String = \"${short} value\"\n  if id == 1 {\n    print(label)\n  }\n  print(\"${label}\")\n}`;
    }
    if (section.n === 4) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s04_${number}.lumex\nstore CurriculumState {\n  state value: Int = 0\n  fn bump(self) -> Void {\n    self.value = self.value + 1\n  }\n}\n\nfn main() -> Void {\n  print(\"${label}\")\n}`;
    }
    if (section.n === 3) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s03_${number}.lumex\nfn curriculum_step(input: Int) -> Int {\n  return input + 1\n}\n\nfn main() -> Void {\n  let result: Int = curriculum_step(4)\n  print(\"${label} \" + str(result))\n}`;
    }
    if (section.n === 2) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s02_${number}.lumex\nfn main() -> Void {\n  let values: List<Int> = [1, 2, 3]\n  let labels: List<String> = [\"one\", \"two\"]\n  print(\"${label}\")\n  print(list_get(labels, 0) + \" \" + str(list_len(values)))\n}`;
    }
    if (section.n === 12) {
        return `module lessons.curriculum\n\n// tutorials/curriculum/s12_${number}.lumex\nfn main() -> Void {\n  let tokens: List<String> = str_split(\"let value Int = 1\", \" \")\n  let encoded: String = json_encode(tokens)\n  let decoded = json_decode(encoded)\n  print(\"${label} tokens \" + str(list_len(tokens)))\n  print(\"Round-trip \" + encoded)\n}`;
    }
    return `module lessons.curriculum\n\n// tutorials/curriculum/s01_${number}.lumex\nfn main() -> Void {\n  let lesson: String = \"${label}\"\n  let value: Int = 7\n  var changed: Int = 0\n  if value > 0 {\n    changed = value + 1\n  }\n  print(lesson + \" \" + str(changed))\n}`;
}

const curriculumLessons = [];
LUMEX_CURRICULUM.forEach(section => {
    section.topics.forEach((topic, topicIndex) => {
        const id = `c${section.n}_${String(topicIndex + 1).padStart(2, '0')}`;
        const title = `${section.n}.${topicIndex + 1} ${topic.t}`;
        curriculumLessons.push({
            id,
            section: section.n,
            sectionName: section.name,
            icon: section.icon,
            titles: { en: title },
            summaries: { en: `${section.name}: ${topic.s} Edit and compile the live playground to see the result.` },
            steps: [
                `${topic.t} · idea`,
                `${topic.t} · source walkthrough`,
                `${topic.t} · compile and read output`,
                `${topic.t} · edit and rerun`,
                `${topic.t} · live preview and check`
            ],
            code: curriculumCode(section, topic, topicIndex)
        });
    });
});
fullTutorials.push(...curriculumLessons);
fullTutorials.unshift(...introTutorials);
