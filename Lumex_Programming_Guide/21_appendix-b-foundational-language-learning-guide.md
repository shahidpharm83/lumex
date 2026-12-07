# Appendix B: Foundational Language Learning Guide

This appendix follows the canonical profile in [DECISIONS.md](DECISIONS.md): indentation-only 4-space blocks, `import`, `class`, `let`/`const`/`var`, `print`, and `+`/`str()` string building.

> **Compiler note:** This appendix documents the target profile, including `Result<T, E>`, `Ok`/`Err`/`?`, named arguments, indentation `match`, and method-style helpers. The current Rust core does not yet implement those; see [DECISIONS.md §5](DECISIONS.md#5-compiler-core-compatibility-matrix) for compiler-core equivalents before running the examples.

COMPLETE LANGUAGE SPECIFICATION & DEVELOPER HANDBOOK
Lumex Programming Language
Keywords, Functions, Classes, Objects, Variables, Data Types, State Management, Logical Expressions, Loops, Transactions, and Views for On-Device AI & Music Generation

Language Overview & Design Philosophy
Lumex (.lumex source files, .lumexb bytecode/bundle format) is a modular, readable, and hardware-aware programming language designed for kid-friendly learning, on-device AI/ML workflows, AI music & voice cloning pipelines, reactive UI state, and safe database transactions. It uses clean 4-space indentation, explicit Result<T, E> error handling, deterministic state reducers, and device-aware execution routing.

| Core Pillar | Primary Constructs | Design Purpose |
| --- | --- | --- |
| Modules & Structure | module, class, fn, view | Organizes code into clean reusable components and UI views |
| Variables & Types | let, var, Int, Float, Bool, String, Result<T, E> | Separates immutable bindings from mutable vars with explicit error types |
| Logic & Control Flow | if, else, while, for, match, return, &&, \|\|, ! | Supports conditional branching, loops, pattern matching, and boolean logic |
| State & Persistence | store, state, action, reduce, tx, insert | Enforces predictable UI state updates and atomic data persistence |
| AI, Music & Routing | DeviceProfile, VoiceSample, VoiceCloneProfile | Keeps lightweight note tasks fast on-device and routes heavy tasks to workers |

## 1. Keywords & Lexical Tokens

Keywords are reserved words in Lumex that define language structure, control flow, reactive state, transactions, and error handling. Because keywords have fixed meaning in the lexer and parser, they cannot be used as variable, function, or class names.

| Keyword | Category | Role in Lumex |
| --- | --- | --- |
| module | Structure | Declares the namespace/module path at the top of a .lumex file |
| class | Object Model | Defines a structured data record/blueprint with typed fields |
| fn | Functions | Defines a reusable function with typed parameters and return type |
| let | Variables | Declares an immutable (read-only) value binding |
| var | Variables | Declares a mutable variable whose value can be reassigned |
| if / else | Control Flow | Executes branches conditionally based on a boolean expression |
| while / for | Loops | Repeats blocks while a condition holds or over a range/collection |
| return | Control Flow | Exits a function and returns a value (or error via Result) |
| match | Pattern Match | Handles Result<T, E> variants or values exhaustively |
| store | State Mgmt | Declares a reactive state container with state and action blocks |
| state | State Mgmt | Declares a reactive field inside a store with a type and default |
| action | State Mgmt | Declares an event/action handler that triggers state changes |
| reduce | State Mgmt | Wraps deterministic state mutations inside an action |
| view | UI Layer | Declares a declarative UI view reading reactive store state |
| tx | Persistence | Starts an atomic transaction block for database/storage writes |
| insert | Persistence | Inserts a new record inside a tx block |
| Ok / Err | Result Type | Constructs a success value (Ok) or error value (Err) for Result<T, E> |

**Example 1.1 — Core Lumex Keywords in a Module, Class, and Function**

```
module kids.music_studio
// Keywords in action: module, class, fn, let, var, if, else, while, return, Ok, Err
class TrackConfig
    title: String
    bpm: Int
fn validate_bpm(bpm: Int) -> Result<Int, String>
    if bpm < 40 || bpm > 240
        return Err("BPM must be between 40 and 240")
    return Ok(bpm)
```

## 2. Variables & Data Types

Lumex distinguishes between immutable bindings (let) and mutable variables (var). Immutable bindings help prevent accidental overwrites in AI pipelines and audio configs, while mutable variables are useful for step counters, loop accumulators, or temporary buffers.

## 2.1 Primitive, Collection & Result Types

| Type | Example Literal | Description & Usage |
| --- | --- | --- |
| Int | 96, -12, 145 | Signed integer for counts, BPM, pitch in Hz, steps, and IDs |
| Float | 0.75, 1.25 | Floating-point number for learning rates, gains, or ratios |
| Bool | true, false | Boolean flag for consent checks, GPU availability, or toggles |
| String | "C4 E4 G4 A4" | Text for lyrics, note sequences, labels, messages, and paths |
| List<T> | [1, 2, 3] | Ordered sequence of elements of type T |
| Result<T, E> | Ok(val) / Err(msg) | Explicit success (T) or error (E) outcome without hidden crashes |

**Example 2.1 — Immutable (let) vs. Mutable (var) Variables and Core Types**

```
module kids.variables_and_types
fn configure_session() -> Result<Bool, String>
    let model_name: String = "Lumex-Melody-Tiny"   // Immutable binding
    let sample_rate: Int = 22050                   // Immutable integer
    let has_consent: Bool = true                   // Immutable boolean
    var current_step: Int = 0                      // Mutable variable
    var active_notes: String = "C4 D4 E4"          // Mutable string
    current_step = current_step + 1
    active_notes = str(active_notes) + " G4"
    if !has_consent
        return Err("Consent required before processing audio")
    print(str(model_name) + " @ " + str(sample_rate) + "Hz -> step " + str(current_step) + ": " + str(active_notes))
    return Ok(true)
```

## 3. Logical Expressions & Operators

Logical expressions evaluate to Bool (true or false) and govern if conditions, while loops, and safety guards. Lumex supports standard comparison operators, logical combinators (&&, ||, !), and arithmetic operators with clear precedence.

| Operator | Type | Meaning & Evaluation |
| --- | --- | --- |
| && | Logical AND | True only when both left and right conditions are true |
| \|\| | Logical OR | True when at least one of left or right conditions is true |
| ! | Logical NOT | Inverts a boolean value (!true is false, !false is true) |
| == / != | Equality | Checks whether two values are equal or not equal |
| <, <=, >, >= | Comparison | Compares numeric ordering (e.g., tempo_bpm >= 60) |
| +, -, *, /, % | Arithmetic | Addition, subtraction, multiplication, division, and remainder |
| ? | Error Propagate | Unwraps Ok(v) or returns Err(e) early from a Result-returning fn |

**Example 3.1 — Compound Boolean Logic with &&, ||, !, and Comparisons**

```
module kids.logical_expressions
fn can_run_voice_clone(has_consent: Bool, duration_sec: Int, ram_mb: Int, worker_ready: Bool) -> Bool
    let valid_sample = has_consent && duration_sec >= 5
    let low_device_ram = ram_mb < 512
    let can_offload = worker_ready || !low_device_ram
    if !valid_sample
        return false
    return can_offload
```

## 4. Functions (fn)

Functions encapsulate reusable logic with explicit parameter types and an optional return type after ->. Functions that can fail—such as input validation, audio synthesis, or worker routing—return Result<SuccessType, ErrorType> so callers handle errors cleanly.

- **Single Responsibility:** Keep functions focused on a single clear responsibility (e.g., validating input, computing tempo, or building a profile).

- **Early Error Return:** Use ? to pass errors upward cleanly instead of silently ignoring failures.

- **Clean Indentation:** Use consistent 4-space indentation inside function bodies for readability.

**Example 4.1 — Defining Functions with Validation and Result<Int, String>**

```
module kids.functions_guide
fn average_tempo(bpm_a: Int, bpm_b: Int) -> Result<Int, String>
    if bpm_a < 40 || bpm_b < 40
        return Err("Tempo values must be at least 40 BPM")
    if bpm_a > 240 || bpm_b > 240
        return Err("Tempo values must not exceed 240 BPM")
    let avg = (bpm_a + bpm_b) / 2
    return Ok(avg)
fn format_melody_header(title: String, avg_bpm: Int) -> String
    return str(title) + " (" + str(avg_bpm) + " BPM)"
```

## 5. Classes & Objects

A class defines a blueprint of named, typed fields representing domain data—such as a voice sample, a cloned voice profile, or a generated song. An object is an instance created from a class with concrete field values, accessed via dot notation (obj.field).

**Example 5.1 — Class Definitions, Object Instantiation, and Field Access**

```
module kids.classes_and_objects
class VoiceSample
    speaker_name: String
    duration_sec: Int
    avg_pitch_hz: Int
    has_consent: Bool
class ClonedSong
    singer_name: String
    lyrics: String
    note_pattern: String
    tempo_bpm: Int
fn create_sample_and_song() -> Result<ClonedSong, String>
    // Instantiating objects from classes
    let sample = VoiceSample
        speaker_name: "Arif",
        duration_sec: 12,
        avg_pitch_hz: 145,
        has_consent: true,
    if !sample.has_consent
        return Err("Speaker consent is missing")
    let song = ClonedSong
        singer_name: sample.speaker_name,
        lyrics: "Akasher nil rong",
        note_pattern: "C4 E4 G4 A4",
        tempo_bpm: 96,
    return Ok(song)
```

## 6. Loops (while, for) & Pattern Matching (match)

Loops repeat actions across training epochs, melody steps, or collections while keeping iteration bounds explicit so resource-constrained devices stay safe. Pattern matching with match lets code inspect Result values (Ok and Err) or discrete cases cleanly.

**Example 6.1 — Bounded while Loop and** **Result Pattern Matching with match**

```
module kids.loops_and_match
fn run_training_steps(max_steps: Int) -> Result<Int, String>
    if max_steps < 1 || max_steps > 100
        return Err("max_steps must be between 1 and 100")
    var step: Int = 0
    var completed: Int = 0
    while step < max_steps
        step = step + 1
        completed = completed + 1
    return Ok(completed)
fn describe_training_outcome(max_steps: Int) -> String
    let outcome = run_training_steps(max_steps)
    match outcome
        Ok(count) => return "Completed " + str(count) + " training steps cleanly",
        Err(reason) => return "Training stopped: " + str(reason),
```

## 7. State Management (store, state, action, reduce) & Transactions (tx)

In reactive applications and AI studios, scattering state mutations across random functions causes bugs. Lumex groups reactive state inside a store, updates state strictly inside reduce blocks within an action, renders UI declaratively in a view, and persists records atomically inside a tx block.

- **store & state:** Holds reactive state fields and exposes named actions.

- **action & reduce:** Mutates state in one predictable place so views always stay in sync.

- **view:** Renders UI elements directly from store state.

- **tx & insert:** Saves related records together as an atomic unit (all succeed or none commit). `tx` and `insert` are Edition 2.0 design extensions; compiler-core code reaches the same data through normal functions and storage helpers.

**Example 7.1 — Store, Action/Reduce, View, and Atomic tx Persistence**

```
module kids.studio_state_and_tx
class VoiceCloneProfile
    speaker_name: String
    base_pitch_hz: Int
    warmth_score: Int
class ClonedSongOutput
    singer_name: String
    lyrics: String
    note_pattern: String
    tempo_bpm: Int
store StudioStore
    var active_singer: String = "None"
    var note_sequence: String = "No notes yet"
    var avg_tempo: Int = 0
    var refresh_tick: Int = 0
    var status_msg: String = "Idle"

    fn apply_song(profile: VoiceCloneProfile, song: ClonedSongOutput)
        active_singer = profile.speaker_name
        note_sequence = song.note_pattern
        avg_tempo = song.tempo_bpm
        refresh_tick = refresh_tick + 1
        status_msg = "Ready: " + str(song.note_pattern) + " @ " + str(song.tempo_bpm) + " BPM"

ui StudioView(st: StudioStore)
    text "Status: " + str(st.status_msg) + " (Tick #" + str(st.refresh_tick) + ")"
    text "Singer: " + str(st.active_singer) + " | Notes: " + str(st.note_sequence) + " | Tempo: " + str(st.avg_tempo) + " BPM"
fn persist_profile_and_song(profile: VoiceCloneProfile, song: ClonedSongOutput) -> Result<Int, String>
    if profile.speaker_name.trim().is_empty() || song.note_pattern.trim().is_empty()
        return Err("Profile speaker and song notes are required")
    tx
        let saved_profile = insert VoiceCloneProfile
            speaker_name: profile.speaker_name.trim(),
            base_pitch_hz: profile.base_pitch_hz,
            warmth_score: profile.warmth_score,
        let saved_song = insert ClonedSongOutput
            singer_name: saved_profile.speaker_name,
            lyrics: song.lyrics.trim(),
            note_pattern: song.note_pattern.trim(),
            tempo_bpm: song.tempo_bpm,
        return Ok(saved_song.id)
```

## 8. Complete End-to-End Lumex Example

The program below brings together keywords, variables, types, logical expressions, classes/objects, functions, loops, pattern matching, store/view state updates, and transactional saving.

**Example 8.1 — Complete End-to-End Lumex Program**

```
module kids.complete_lumex_demo
class MusicTask
    title: String
    notes: String
    tempo_bpm: Int
    heavy_voice: Bool
fn route_and_run(task: MusicTask, worker_online: Bool) -> Result<String, String>
    if task.title.trim().is_empty() || task.tempo_bpm < 40
        return Err("Invalid task configuration")
    let target = if !task.heavy_voice
        "on_device"
    else if worker_online
        "strong_worker"
    else
        return Err("Worker offline for heavy voice task")
    var pass_count: Int = 0
    while pass_count < 2
        pass_count = pass_count + 1
    return Ok(str(task.title) + " [" + str(target) + "] passes=" + str(pass_count) + " notes=" + str(task.notes))
fn main() -> Result<Bool, String>
    let st = StudioStore()
    let profile = VoiceCloneProfile(speaker_name: "Arif", base_pitch_hz: 145, warmth_score: 85)
    let song = ClonedSongOutput(singer_name: "Arif", lyrics: "Surer akash", note_pattern: "C4 D4 E4 G4", tempo_bpm: 102)
    let task = MusicTask(title: "Melody Pass", notes: song.note_pattern, tempo_bpm: song.tempo_bpm, heavy_voice: false)
    let routed = route_and_run(task, true)?
    let saved_id = persist_profile_and_song(profile, song)?
    st.apply_song(profile, song)
    StudioView(st)
    print(str(routed) + " | saved_id=" + str(saved_id))
    return Ok(true)
```
