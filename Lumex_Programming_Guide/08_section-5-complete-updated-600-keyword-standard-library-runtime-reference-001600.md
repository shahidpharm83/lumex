# Section 5: Complete Updated 600-Keyword Standard Library & Runtime Reference (001–600)

> **Canonical 001-600 catalog.** This is the canonical numbering for standard-library built-ins 001-600; Section 7 continues at 601-1200. Type signatures below are normalized to the canonical `Int`, `Float`, `Bool`, `String`, `List`, and `Map` spellings. Older SDK documents printed `str`, `u32`, `i64`, `f64`, `f32`, `bitflag`, `list<...>`, and `map<...>`; those are legacy aliases. Import with `import lumex.std`, not `use lumex.std`.

All 600 standard-library and runtime keywords below use concise Lumex names for direct access through **import lumex.std** and full indexing in both syntax-first and visual IDE modes.

**Domain 1: Core Strings, Math, Algebra, Scientific & Collections (001–075)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 001 | str_len | (s: String) -> Int | Returns UTF-8 byte/character length of a string. |
| 002 | str_trim | (s: String) -> String | Trims leading and trailing whitespace. |
| 003 | str_split | (s: String, sep: String) -> List<String> | Splits a string by delimiter into a list. |
| 004 | str_join | (items: List<String>, sep: String) -> String | Joins a list of strings using separator. |
| 005 | str_replace | (s: String, old: String, new: String) -> String | Replaces occurrences of substring. |
| 006 | str_contains | (s: String, sub: String) -> Bool | Checks whether substring exists. |
| 007 | str_starts_with | (s: String, prefix: String) -> Bool | Checks whether string starts with prefix. |
| 008 | str_ends_with | (s: String, suffix: String) -> Bool | Checks whether string ends with suffix. |
| 009 | str_to_upper | (s: String) -> String | Converts string to uppercase. |
| 010 | str_to_lower | (s: String) -> String | Converts string to lowercase. |
| 011 | str_slice | (s: String, start: Int, end: Int) -> String | Extracts safe UTF-8 substring slice. |
| 012 | str_pad_left | (s: String, width: Int, ch: String) -> String | Pads string on the left to target width. |
| 013 | str_pad_right | (s: String, width: Int, ch: String) -> String | Pads string on the right to target width. |
| 014 | str_to_int | (s: String) -> Int | Parses decimal string into 64-bit integer. |
| 015 | str_to_float | (s: String) -> Float | Parses numeric string into 64-bit float. |
| 016 | int_to_str | (v: Int) -> String | Formats 64-bit integer as string. |
| 017 | float_to_str | (v: Float, prec: Int) -> String | Formats float with fixed decimal precision. |
| 018 | char_is_digit | (code: Int) -> Bool | Checks if Unicode scalar is ASCII digit. |
| 019 | char_is_alpha | (code: Int) -> Bool | Checks if Unicode scalar is alphabetic. |
| 020 | str_format | (tpl: String, args: List<String>) -> String | Interpolates positional template placeholders. |
| 021 | math_abs | (v: Float) -> Float | Returns absolute magnitude of float. |
| 022 | math_min | (a: Float, b: Float) -> Float | Returns smaller of two values. |
| 023 | math_max | (a: Float, b: Float) -> Float | Returns larger of two values. |
| 024 | math_clamp | (v: Float, lo: Float, hi: Float) -> Float | Clamps value inside [lo, hi]. |
| 025 | math_floor | (v: Float) -> Float | Rounds down to nearest integer value. |
| 026 | math_ceil | (v: Float) -> Float | Rounds up to nearest integer value. |
| 027 | math_round | (v: Float) -> Float | Rounds to nearest integer value. |
| 028 | math_sqrt | (v: Float) -> Float | Computes square root. |
| 029 | math_pow | (base: Float, exp: Float) -> Float | Raises base to exponent power. |
| 030 | math_sin | (rad: Float) -> Float | Computes sine in radians. |
| 031 | math_cos | (rad: Float) -> Float | Computes cosine in radians. |
| 032 | math_tan | (rad: Float) -> Float | Computes tangent in radians. |
| 033 | math_atan2 | (y: Float, x: Float) -> Float | Computes four-quadrant arctangent. |
| 034 | math_log | (v: Float) -> Float | Computes natural logarithm ln(v). |
| 035 | math_log10 | (v: Float) -> Float | Computes base-10 logarithm. |
| 036 | math_exp | (v: Float) -> Float | Computes e^v exponential. |
| 037 | math_lerp | (a: Float, b: Float, t: Float) -> Float | Linear interpolation between a and b. |
| 038 | math_gcd | (a: Int, b: Int) -> Int | Computes greatest common divisor. |
| 039 | math_lcm | (a: Int, b: Int) -> Int | Computes least common multiple. |
| 040 | rand_u64 | () -> Int | Generates fast PRNG 64-bit unsigned integer. |
| 041 | rand_range | (lo: Int, hi: Int) -> Int | Generates random integer in [lo, hi). |
| 042 | rand_f64 | () -> Float | Generates uniform float in [0.0, 1.0). |
| 043 | list_new | () -> List<any> | Allocates an empty growable list. |
| 044 | list_len | (xs: List<any>) -> Int | Returns element count in list. |
| 045 | list_push | (xs: List<any>, item: any) -> Void | Appends element to end of list. |
| 046 | list_pop | (xs: List<any>) -> any | Removes and returns last element. |
| 047 | list_get | (xs: List<any>, idx: Int) -> any | Fetches element at index. |
| 048 | list_set | (xs: List<any>, idx: Int, val: any) -> Void | Updates element at index. |
| 049 | list_insert | (xs: List<any>, idx: Int, val: any) -> Void | Inserts element at index. |
| 050 | list_remove | (xs: List<any>, idx: Int) -> any | Removes element at index. |
| 051 | list_clear | (xs: List<any>) -> Void | Clears all elements from list. |
| 052 | list_slice | (xs: List<any>, s: Int, e: Int) -> List<any> | Returns sub-list slice [s, e). |
| 053 | list_concat | (a: List<any>, b: List<any>) -> List<any> | Concatenates two lists into a new list. |
| 054 | list_reverse | (xs: List<any>) -> Void | Reverses list in place. |
| 055 | list_sort | (xs: List<any>) -> Void | Sorts comparable list elements. |
| 056 | list_find | (xs: List<any>, pred: fn) -> any | Finds first element matching predicate. |
| 057 | list_filter | (xs: List<any>, pred: fn) -> List<any> | Filters elements matching predicate. |
| 058 | list_map | (xs: List<any>, mapper: fn) -> List<any> | Maps each element to a new list. |
| 059 | list_reduce | (xs: List<any>, init: any, f: fn) -> any | Folds list into a single accumulator. |
| 060 | map_new | () -> Map<any, any> | Creates an empty hash map. |
| 061 | map_len | (m: Map<any, any>) -> Int | Returns key-value entry count. |
| 062 | map_put | (m: Map<any, any>, k: any, v: any) -> Void | Inserts or overwrites key-value entry. |
| 063 | map_get | (m: Map<any, any>, k: any) -> any | Retrieves value for key. |
| 064 | map_has | (m: Map<any, any>, k: any) -> Bool | Checks if key exists in map. |
| 065 | map_del | (m: Map<any, any>, k: any) -> Bool | Deletes entry by key. |
| 066 | map_keys | (m: Map<any, any>) -> List<any> | Returns list of all keys. |
| 067 | map_vals | (m: Map<any, any>) -> List<any> | Returns list of all values. |
| 068 | set_new | () -> set<any> | Creates an empty hash set. |
| 069 | set_add | (s: set<any>, v: any) -> Bool | Adds unique element to set. |
| 070 | set_has | (s: set<any>, v: any) -> Bool | Checks set membership. |
| 071 | set_del | (s: set<any>, v: any) -> Bool | Removes element from set. |
| 072 | set_union | (a: set<any>, b: set<any>) -> set<any> | Returns union of two sets. |
| 073 | set_intersect | (a: set<any>, b: set<any>) -> set<any> | Returns intersection of two sets. |
| 074 | bytes_new | (cap: Int) -> bytes | Allocates byte buffer with capacity. |
| 075 | bytes_len | (buf: bytes) -> Int | Returns byte buffer length. |

**Domain 2: Memory Arenas, Zero-GC Lifetimes, Concurrency & Channels (076–135)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 076 | arena_new | (bytes: Int) -> arena | Creates a region memory arena for zero-GC bulk allocation. |
| 077 | arena_alloc | (a: arena, size: Int, align: Int) -> ptr | Allocates aligned block inside arena. |
| 078 | arena_reset | (a: arena) -> Void | Resets arena cursor in O(1) without GC pause. |
| 079 | arena_free | (a: arena) -> Void | Releases arena backing memory. |
| 080 | pool_new | (item_size: Int, count: Int) -> pool | Creates fixed-size object slab pool. |
| 081 | pool_take | (p: pool) -> ptr | Acquires free slot from object pool. |
| 082 | pool_give | (p: pool, slot: ptr) -> Void | Returns slot to object pool. |
| 083 | mem_copy | (dst: ptr, src: ptr, len: Int) -> Void | Copies raw non-overlapping memory. |
| 084 | mem_zero | (dst: ptr, len: Int) -> Void | Zero-fills memory region. |
| 085 | mem_eq | (a: ptr, b: ptr, len: Int) -> Bool | Compares two memory slices. |
| 086 | buf_ring_new | (cap: Int) -> ring_buf | Creates lock-free SPSC ring buffer. |
| 087 | buf_ring_push | (rb: ring_buf, val: any) -> Bool | Pushes item into ring buffer. |
| 088 | buf_ring_pop | (rb: ring_buf) -> any | Pops oldest item from ring buffer. |
| 089 | owned_box | (val: any) -> box | Wraps value in single-owner heap box. |
| 090 | owned_drop | (b: box) -> Void | Deterministically drops owned box. |
| 091 | arc_new | (val: any) -> arc | Creates atomic reference-counted handle. |
| 092 | arc_clone | (h: arc) -> arc | Increments atomic ref count and clones handle. |
| 093 | arc_drop | (h: arc) -> Void | Decrements atomic ref count; frees at zero. |
| 094 | spawn | (task_fn: fn) -> task_handle | Spawns lightweight concurrent task on Rust work-stealing runtime. |
| 095 | await | (h: task_handle) -> any | Awaits task completion and returns result. |
| 096 | await_all | (hs: List<task_handle>) -> List<any> | Awaits all tasks concurrently. |
| 097 | await_race | (hs: List<task_handle>) -> any | Returns first completed task result. |
| 098 | task_cancel | (h: task_handle) -> Void | Signals cooperative cancellation. |
| 099 | task_yield | () -> Void | Yields execution slice to scheduler. |
| 100 | sleep_ms | (ms: Int) -> Void | Suspends current task for milliseconds. |
| 101 | sleep_us | (us: Int) -> Void | Suspends current task for microseconds. |
| 102 | chan_new | (cap: Int) -> chan | Creates bounded multi-producer multi-consumer channel. |
| 103 | chan_send | (c: chan, val: any) -> Bool | Sends message through channel. |
| 104 | chan_recv | (c: chan) -> any | Receives next message from channel. |
| 105 | chan_try_recv | (c: chan) -> any | Non-blocking channel receive. |
| 106 | chan_close | (c: chan) -> Void | Closes channel to further sends. |
| 107 | mutex_new | (val: any) -> mutex | Creates mutual exclusion lock around state. |
| 108 | mutex_lock | (m: mutex) -> guard | Acquires exclusive mutex lock. |
| 109 | mutex_unlock | (g: guard) -> Void | Releases mutex lock. |
| 110 | rwlock_new | (val: any) -> rwlock | Creates reader-writer lock. |
| 111 | rwlock_read | (rw: rwlock) -> guard | Acquires shared read lock. |
| 112 | rwlock_write | (rw: rwlock) -> guard | Acquires exclusive write lock. |
| 113 | atomic_i64_new | (v: Int) -> atomic_i64 | Creates atomic 64-bit integer. |
| 114 | atomic_load | (a: atomic_i64) -> Int | Atomically loads value. |
| 115 | atomic_store | (a: atomic_i64, v: Int) -> Void | Atomically stores value. |
| 116 | atomic_add | (a: atomic_i64, delta: Int) -> Int | Atomically adds delta and returns previous. |
| 117 | atomic_cas | (a: atomic_i64, exp: Int, new: Int) -> Bool | Atomic compare-and-swap. |
| 118 | worker_pool | (threads: Int) -> pool_exec | Creates dedicated CPU worker thread pool. |
| 119 | worker_exec | (p: pool_exec, job: fn) -> task_handle | Dispatches CPU-bound closure to worker pool. |
| 120 | debounce | (ms: Int, f: fn) -> fn | Creates debounced wrapper function. |
| 121 | throttle | (ms: Int, f: fn) -> fn | Creates rate-throttled wrapper function. |
| 122 | timer_once | (ms: Int, f: fn) -> timer_id | Schedules one-shot timer callback. |
| 123 | timer_every | (ms: Int, f: fn) -> timer_id | Schedules repeating interval timer. |
| 124 | timer_stop | (id: timer_id) -> Void | Cancels active timer. |
| 125 | now_mono_us | () -> Int | Monotonic clock timestamp in microseconds. |
| 126 | now_wall_ms | () -> Int | UTC wall-clock epoch milliseconds. |
| 127 | cpu_count | () -> Int | Returns logical CPU core count. |
| 128 | mem_rss_bytes | () -> Int | Returns current process resident memory. |
| 129 | gc_stats | () -> String | Returns 'zero-gc: deterministic arenas/ownership'. |
| 130 | panic | (msg: String) -> Void | Aborts unrecoverable state with diagnostic trace. |
| 131 | assert_true | (cond: Bool, msg: String) -> Void | Asserts invariant condition. |
| 132 | assert_eq | (a: any, b: any, msg: String) -> Void | Asserts structural equality. |
| 133 | once_init | (f: fn) -> any | Executes initializer closure exactly once. |
| 134 | scope_defer | (cleanup: fn) -> Void | Runs cleanup deterministically on scope exit. |
| 135 | pipeline_stage | (name: String, workers: Int, f: fn) -> stage | Creates parallel streaming pipeline stage. |

**Domain 3: Reactive State Stores, Signals, Offline Sync & Undo/Redo (136–185)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 136 | signal_new | (init: any) -> signal | Creates fine-grained reactive signal. |
| 137 | signal_get | (s: signal) -> any | Reads signal value and tracks dependency. |
| 138 | signal_set | (s: signal, v: any) -> Void | Updates signal and marks subscribers dirty. |
| 139 | signal_update | (s: signal, f: fn) -> Void | Transforms signal value atomically. |
| 140 | computed_new | (f: fn) -> signal | Creates memoized derived reactive signal. |
| 141 | effect_watch | (f: fn) -> effect_id | Runs reactive side effect when dependencies change. |
| 142 | effect_stop | (id: effect_id) -> Void | Disposes reactive watcher. |
| 143 | batch_updates | (f: fn) -> Void | Coalesces multiple state writes into one frame commit. |
| 144 | store_get | (store_name: String) -> any | Fetches singleton store instance. |
| 145 | store_reset | (store_name: String) -> Void | Resets store fields to initial defaults. |
| 146 | store_snapshot | (store_name: String) -> String | Serializes store state to JSON snapshot. |
| 147 | store_restore | (store_name: String, snap: String) -> Void | Restores store state from snapshot. |
| 148 | keep_state_bind | (key: String, init: any) -> signal | Binds state preserved across 240Hz hot reload. |
| 149 | history_new | (max_steps: Int) -> history | Creates undo/redo state history stack. |
| 150 | history_push | (h: history, state: any) -> Void | Pushes state checkpoint onto undo stack. |
| 151 | history_undo | (h: history) -> any | Steps backward in state history. |
| 152 | history_redo | (h: history) -> any | Steps forward in state history. |
| 153 | history_can_undo | (h: history) -> Bool | Returns true if undo stack is non-empty. |
| 154 | history_can_redo | (h: history) -> Bool | Returns true if redo stack is non-empty. |
| 155 | persist_set | (key: String, val: String) -> Void | Writes key-value state to local storage. |
| 156 | persist_get | (key: String) -> String | Reads persisted value by key. |
| 157 | persist_del | (key: String) -> Void | Deletes persisted key. |
| 158 | persist_clear | () -> Void | Clears app local persistence store. |
| 159 | sync_queue_new | (name: String) -> sync_q | Creates offline-first mutation queue. |
| 160 | sync_queue_push | (q: sync_q, op: String, payload: String) -> Void | Enqueues offline mutation while disconnected. |
| 161 | sync_queue_len | (q: sync_q) -> Int | Returns pending offline mutation count. |
| 162 | sync_queue_run_now | (q: sync_q) -> Int | Flushes queued mutations to remote server. |
| 163 | sync_merge_lww | (local: String, remote: String) -> String | Last-Write-Wins conflict resolution merge. |
| 164 | sync_merge_crdt | (local: String, remote: String) -> String | CRDT state merge for collaborative offline edits. |
| 165 | net_is_online | () -> Bool | Checks active network connectivity. |
| 166 | net_on_change | (cb: fn) -> Void | Subscribes to online/offline transitions. |
| 167 | form_new | (schema: String) -> form_ctx | Creates reactive form controller. |
| 168 | form_set_field | (f: form_ctx, name: String, v: String) -> Void | Updates form field value. |
| 169 | form_get_field | (f: form_ctx, name: String) -> String | Reads current form field value. |
| 170 | form_validate | (f: form_ctx) -> Bool | Runs form validation rules. |
| 171 | form_error | (f: form_ctx, name: String) -> String | Returns validation error message for field. |
| 172 | form_reset | (f: form_ctx) -> Void | Resets form values and errors. |
| 173 | query_cache_get | (key: String) -> any | Reads cached remote query response. |
| 174 | query_cache_set | (key: String, val: any, ttl_ms: Int) -> Void | Caches query result with TTL. |
| 175 | query_invalidate | (prefix: String) -> Void | Invalidates cached queries matching prefix. |
| 176 | event_bus_emit | (topic: String, payload: any) -> Void | Publishes typed event on local bus. |
| 177 | event_bus_on | (topic: String, cb: fn) -> Int | Subscribes handler to event topic. |
| 178 | event_bus_off | (sub_id: Int) -> Void | Unsubscribes event bus listener. |
| 179 | state_machine_new | (init: String, spec: String) -> fsm | Creates finite state machine. |
| 180 | state_machine_send | (m: fsm, event: String) -> String | Dispatches transition event to FSM. |
| 181 | state_machine_curr | (m: fsm) -> String | Returns current FSM state name. |
| 182 | ui_commit | (fn_or_val: any) -> Void | Commits background task result onto UI thread. |
| 183 | selector_new | (store: String, proj: fn) -> signal | Subscribes only to selected slice of store. |
| 184 | diff_json | (a: String, b: String) -> String | Computes RFC-6902 JSON patch diff. |
| 185 | patch_json | (doc: String, patch: String) -> String | Applies JSON patch to document. |

**Domain 4:** **Cross-Platform 240Hz UI, Platform Theming, Safe Areas & Gestures (186–285)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 186 | run_app | (root_screen: any) -> Void | Mounts root UI screen and starts 240Hz render loop. |
| 187 | view_root | (fps_cap: Int) -> node | Creates root viewport container with frame budget. |
| 188 | panel | (pad: Float) -> node | Creates surface container panel. |
| 189 | col | (gap: Float) -> node | Creates vertical flex/stack layout. |
| 190 | row | (gap: Float) -> node | Creates horizontal flex/stack layout. |
| 191 | split_row | (gap: Float) -> node | Creates adaptive multi-pane split view. |
| 192 | grid | (cols: Int, gap: Float) -> node | Creates responsive grid layout. |
| 193 | stack_z | () -> node | Creates overlapping Z-axis layer stack. |
| 194 | scroll_view | (axis: String) -> node | Creates physics-damped scrollable container. |
| 195 | list | (recycle: Bool) -> node | Creates virtualized 240Hz recycled list. |
| 196 | text | (content: String) -> node | Renders styled text element. |
| 197 | btn | (label: String) -> node | Renders platform-native interactive button. |
| 198 | input | (placeholder: String) -> node | Renders single-line or multi-line text input. |
| 199 | checkbox | (checked: Bool) -> node | Renders platform-styled checkbox. |
| 200 | switch_toggle | (on: Bool) -> node | Renders native toggle switch. |
| 201 | slider | (min: Float, max: Float, val: Float) -> node | Renders continuous value slider. |
| 202 | dropdown | (items: List<String>, sel: String) -> node | Renders native dropdown/picker control. |
| 203 | image | (src: String) -> node | Renders cached raster/SVG image. |
| 204 | icon | (name: String, size: Float) -> node | Renders vector icon glyph. |
| 205 | badge | (label: String) -> node | Renders status pill/badge. |
| 206 | progress_bar | (ratio: Float) -> node | Renders determinate progress bar. |
| 207 | spinner | (size: Float) -> node | Renders platform activity indicator. |
| 208 | card | (elevation: Float) -> node | Renders elevated surface card. |
| 209 | divider | (thickness: Float) -> node | Renders hairline separator. |
| 210 | spacer | (flex: Float) -> node | Inserts flexible layout space. |
| 211 | modal | (open: Bool) -> node | Renders modal dialog overlay. |
| 212 | drawer | (open: Bool, side: String) -> node | Renders slide-out navigation drawer. |
| 213 | bottom_sheet | (open: Bool) -> node | Renders mobile bottom sheet. |
| 214 | tabs | (titles: List<String>, active: Int) -> node | Renders tabbed navigation bar. |
| 215 | app_bar | (title: String) -> node | Renders platform top navigation bar. |
| 216 | bottom_nav | (items: List<String>, active: Int) -> node | Renders mobile bottom navigation bar. |
| 217 | toast_show | (msg: String, ms: Int) -> Void | Displays non-blocking toast/snackbar. |
| 218 | canvas_2d | (w: Float, h: Float) -> canvas | Creates hardware-accelerated 2D drawing canvas. |
| 219 | canvas_rect | (c: canvas, x: Float, y: Float, w: Float, h: Float) -> Void | Draws filled/stroked rectangle. |
| 220 | canvas_circle | (c: canvas, cx: Float, cy: Float, r: Float) -> Void | Draws circle on canvas. |
| 221 | canvas_line | (c: canvas, x1: Float, y1: Float, x2: Float, y2: Float) -> Void | Draws anti-aliased line segment. |
| 222 | canvas_path | (c: canvas, svg_d: String) -> Void | Draws vector SVG path. |
| 223 | canvas_text | (c: canvas, txt: String, x: Float, y: Float) -> Void | Draws GPU-cached text on canvas. |
| 224 | platform_init | (target: String) -> Void | Initializes platform adapter (android/ios/windows/linux/macos/harmonyos/embedded/web). |
| 225 | platform_name | () -> String | Returns active target platform identifier. |
| 226 | platform_is_mobile | () -> Bool | Returns true on Android/iOS/mobile targets. |
| 227 | platform_is_desktop | () -> Bool | Returns true on Windows/macOS/Linux desktop. |
| 228 | view_width | () -> Float | Returns logical viewport width in dp. |
| 229 | view_height | () -> Float | Returns logical viewport height in dp. |
| 230 | pixel_ratio | () -> Float | Returns display DPI scale factor. |
| 231 | safe_area_top | () -> Float | Returns top status bar / notch inset. |
| 232 | safe_area_bottom | () -> Float | Returns bottom home indicator / nav inset. |
| 233 | safe_area_left | () -> Float | Returns left landscape safe inset. |
| 234 | safe_area_right | () -> Float | Returns right landscape safe inset. |
| 235 | color_hex | (hex: String) -> color | Parses #RRGGBB or #RRGGBBAA color token. |
| 236 | color_rgba | (r: Int, g: Int, b: Int, a: Float) -> color | Constructs RGBA color value. |
| 237 | theme_set_mode | (mode: String) -> Void | Switches light, dark, or system theme. |
| 238 | theme_token | (name: String) -> any | Resolves active platform theme token. |
| 239 | radius_set | (r: Float) -> Void | Sets platform corner radius token. |
| 240 | shadow_set | (blur: Float, color: String) -> Void | Sets elevation shadow token. |
| 241 | font_load | (family: String, path: String) -> Void | Registers custom font asset. |
| 242 | font_weight | (weight: String) -> Void | Sets active typography weight token. |
| 243 | anim_spring | (target: any, stiffness: Float, damping: Float) -> Void | Runs 240Hz spring physics animation. |
| 244 | anim_tween | (from: Float, to: Float, ms: Int, ease: String) -> anim | Creates eased keyframe interpolation. |
| 245 | anim_stop | (a: anim) -> Void | Stops active animation. |
| 246 | gesture_tap | (node_id: String, cb: fn) -> Void | Binds tap/click handler. |
| 247 | gesture_double_tap | (node_id: String, cb: fn) -> Void | Binds double-tap handler. |
| 248 | gesture_long_press | (node_id: String, cb: fn) -> Void | Binds long-press gesture handler. |
| 249 | gesture_swipe | (node_id: String, cb: fn) -> Void | Binds directional swipe gesture. |
| 250 | gesture_pan | (node_id: String, cb: fn) -> Void | Binds continuous drag/pan deltas. |
| 251 | gesture_pinch | (node_id: String, cb: fn) -> Void | Binds multi-touch pinch zoom scale. |
| 252 | haptic_tap | (style: String) -> Void | Triggers native haptic feedback (light/medium/heavy). |
| 253 | focus_request | (node_id: String) -> Void | Moves keyboard/input focus to node. |
| 254 | focus_clear | () -> Void | Clears active input focus. |
| 255 | keyboard_height | () -> Float | Returns virtual on-screen keyboard height. |
| 256 | clipboard_set | (text: String) -> Void | Writes text to system clipboard. |
| 257 | clipboard_get | () -> String | Reads text from system clipboard. |
| 258 | nav_push | (route: String, params: Map<String, any>) -> Void | Pushes new screen onto navigation stack. |
| 259 | nav_pop | () -> Void | Pops top screen from navigation stack. |
| 260 | nav_replace | (route: String, params: Map<String, any>) -> Void | Replaces active screen route. |
| 261 | nav_can_pop | () -> Bool | Checks if navigation back stack has history. |
| 262 | a11y_label | (node_id: String, label: String) -> Void | Sets screen-reader accessibility label. |
| 263 | a11y_role | (node_id: String, role: String) -> Void | Sets semantic accessibility role. |
| 264 | a11y_announce | (msg: String) -> Void | Triggers live screen-reader announcement. |
| 265 | mark_dirty | (node_id: String) -> Void | Marks UI subtree dirty for next 240Hz frame. |
| 266 | frame_time_us | () -> Int | Returns last rendered frame time in microseconds. |
| 267 | jank_count | () -> Int | Returns count of frames exceeding budget. |
| 268 | fps_current | () -> Float | Returns live measured frames per second. |
| 269 | window_set_title | (title: String) -> Void | Sets desktop/web window title. |
| 270 | window_set_size | (w: Int, h: Int) -> Void | Resizes desktop window. |
| 271 | window_fullscreen | (enabled: Bool) -> Void | Toggles fullscreen mode. |
| 272 | tray_icon_set | (icon: String, tooltip: String) -> Void | Configures desktop system tray icon. |
| 273 | menu_bar_set | (spec_json: String) -> Void | Configures native macOS/Windows/Linux menu bar. |
| 274 | file_picker_open | (exts: List<String>) -> String | Opens native OS file dialog. |
| 275 | file_picker_save | (default_name: String) -> String | Opens native OS save-file dialog. |
| 276 | share_sheet | (text: String, url: String) -> Void | Invokes native OS share sheet. |
| 277 | camera_capture | () -> String | Captures image via native camera/simulator. |
| 278 | geo_location | () -> Map<String, Float> | Reads latitude/longitude coordinates. |
| 279 | biometric_auth | (reason: String) -> Bool | Prompts FaceID/TouchID/Fingerprint auth. |
| 280 | push_notif_token | () -> String | Retrieves push notification device token. |
| 281 | local_notif_show | (title: String, body: String) -> Void | Displays OS local notification. |
| 282 | deep_link_on | (cb: fn) -> Void | Registers incoming URI deep-link listener. |
| 283 | locale_current | () -> String | Returns active BCP-47 locale tag. |
| 284 | i18n_tr | (key: String) -> String | Translates key using bundled locale dictionary. |
| 285 | audio_play | (asset_path: String) -> Void | Plays UI sound effect or audio clip. |

**Domain 5: Fullstack HTTP, WebSockets, Database, ORM, Cache & Background Jobs (286–385)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 286 | http_server | (host: String, port: Int) -> server | Creates high-throughput Rust HTTP/2+3 server. |
| 287 | router_new | () -> router | Creates radix-tree HTTP route dispatcher. |
| 288 | route_get | (r: router, path: String, h: fn) -> Void | Registers GET endpoint. |
| 289 | route_post | (r: router, path: String, h: fn) -> Void | Registers POST endpoint. |
| 290 | route_put | (r: router, path: String, h: fn) -> Void | Registers PUT endpoint. |
| 291 | route_patch | (r: router, path: String, h: fn) -> Void | Registers PATCH endpoint. |
| 292 | route_delete | (r: router, path: String, h: fn) -> Void | Registers DELETE endpoint. |
| 293 | route_group | (r: router, prefix: String, mw: fn) -> router | Creates prefixed route group with middleware. |
| 294 | http_listen | (srv: server, r: router) -> Void | Starts listening for incoming HTTP connections. |
| 295 | http_json | (status: Int, body: any) -> response | Builds JSON HTTP response. |
| 296 | http_text | (status: Int, body: String) -> response | Builds plain-text HTTP response. |
| 297 | http_html | (status: Int, html: String) -> response | Builds HTML HTTP response. |
| 298 | http_bytes | (status: Int, data: bytes, mime: String) -> response | Builds binary/file HTTP response. |
| 299 | http_stream | (status: Int, ch: chan) -> response | Streams chunked SSE/NDJSON response. |
| 300 | hdr_get | (req: request, name: String) -> String | Reads request header (case-insensitive). |
| 301 | hdr_set | (res: response, name: String, val: String) -> Void | Sets response header. |
| 302 | param_get | (req: request, name: String) -> String | Reads path parameter (e.g., :id). |
| 303 | query_get | (req: request, name: String) -> String | Reads URL query parameter. |
| 304 | body_text | (req: request) -> String | Reads raw UTF-8 request body. |
| 305 | body_json | (req: request) -> Map<String, any> | Parses JSON request body. |
| 306 | body_bytes | (req: request) -> bytes | Reads raw binary request body. |
| 307 | cookie_get | (req: request, name: String) -> String | Reads HTTP cookie value. |
| 308 | cookie_set | (res: response, name: String, val: String, opts: String) -> Void | Sets HttpOnly/Secure cookie. |
| 309 | http_get | (url: String) -> response | Performs outbound HTTP GET request. |
| 310 | http_post | (url: String, body: any) -> response | Performs outbound HTTP POST request. |
| 311 | http_put | (url: String, body: any) -> response | Performs outbound HTTP PUT request. |
| 312 | http_delete | (url: String) -> response | Performs outbound HTTP DELETE request. |
| 313 | http_fetch | (opts: Map<String, any>) -> response | Custom HTTP client request with headers/timeout. |
| 314 | ws_upgrade | (req: request, handlers: Map<String, fn>) -> response | Upgrades HTTP request to WebSocket. |
| 315 | ws_connect | (url: String) -> ws_conn | Opens outbound WebSocket client connection. |
| 316 | ws_send | (conn: ws_conn, msg: String) -> Bool | Sends text frame over WebSocket. |
| 317 | ws_send_bin | (conn: ws_conn, data: bytes) -> Bool | Sends binary frame over WebSocket. |
| 318 | ws_close | (conn: ws_conn) -> Void | Gracefully closes WebSocket connection. |
| 319 | ws_room_join | (room: String, conn: ws_conn) -> Void | Subscribes WebSocket client to room. |
| 320 | ws_room_leave | (room: String, conn: ws_conn) -> Void | Removes WebSocket client from room. |
| 321 | ws_room_broadcast | (room: String, msg: String) -> Int | Broadcasts message to all clients in room. |
| 322 | pool_cfg | (min: Int, max: Int, timeout_ms: Int) -> db_cfg | Configures database connection pool. |
| 323 | db_connect | (driver: String, uri: String) -> db_pool | Connects to PostgreSQL, MySQL, SQLite, or embedded KV. |
| 324 | db_ping | (db: db_pool) -> Bool | Checks database pool health. |
| 325 | db_exec | (db: db_pool, sql: String, params: List<any>) -> Int | Executes parameterized SQL statement. |
| 326 | db_query | (db: db_pool, sql: String, params: List<any>) -> List<map> | Executes parameterized SQL query. |
| 327 | db_query_one | (db: db_pool, sql: String, params: List<any>) -> map | Fetches single row or empty map. |
| 328 | db_tx | (db: db_pool, f: fn) -> any | Runs closure inside ACID database transaction. |
| 329 | tx_commit | (tx: db_tx) -> Void | Commits active database transaction. |
| 330 | tx_rollback | (tx: db_tx) -> Void | Rolls back active database transaction. |
| 331 | db_migrate | (db: db_pool, dir: String) -> Int | Applies pending SQL schema migrations. |
| 332 | orm_insert | (db_or_tx: any, record: any) -> any | Inserts typed model record. |
| 333 | orm_update | (db_or_tx: any, record: any) -> Int | Updates typed model by primary key. |
| 334 | orm_upsert | (db_or_tx: any, record: any, conflict: String) -> any | Inserts or updates on conflict. |
| 335 | orm_delete | (db_or_tx: any, model: String, id: any) -> Bool | Deletes record by primary key. |
| 336 | orm_find_by_id | (db: db_pool, model: String, id: any) -> any | Finds single model instance by primary key. |
| 337 | orm_query | (db: db_pool, model: String, filter: map) -> List<any> | Queries model records with typed filters. |
| 338 | orm_count | (db: db_pool, model: String, filter: map) -> Int | Counts matching model records. |
| 339 | orm_paginate | (db: db_pool, model: String, page: Int, size: Int) -> map | Returns paginated items + total metadata. |
| 340 | cache_new | (max_entries: Int) -> cache | Creates high-speed sharded in-memory LRU/TTL cache. |
| 341 | cache_put | (c: cache, key: String, val: any, ttl_s: Int) -> Void | Stores entry in cache with TTL. |
| 342 | cache_get | (c: cache, key: String) -> any | Retrieves entry from cache if unexpired. |
| 343 | cache_del | (c: cache, key: String) -> Bool | Evicts key from cache. |
| 344 | cache_incr | (c: cache, key: String, delta: Int) -> Int | Atomically increments numeric counter in cache. |
| 345 | redis_connect | (uri: String) -> redis_client | Connects to external Redis/Valkey cluster. |
| 346 | redis_cmd | (r: redis_client, args: List<String>) -> any | Executes Redis command. |
| 347 | job_q_new | (name: String) -> job_queue | Creates persistent background job queue. |
| 348 | job_q_push | (q: job_queue, kind: String, payload: String) -> String | Enqueues background job and returns job ID. |
| 349 | job_q_pop | (q: job_queue) -> Map<String, any> | Leases next ready job from queue. |
| 350 | job_q_ack | (q: job_queue, job_id: String) -> Void | Acknowledges successful job completion. |
| 351 | job_q_nack | (q: job_queue, job_id: String, retry_ms: Int) -> Void | Requeues failed job with backoff delay. |
| 352 | cron_schedule | (expr: String, f: fn) -> cron_id | Registers cron expression background task. |
| 353 | pubsub_pub | (topic: String, msg: String) -> Void | Publishes message to distributed pub/sub. |
| 354 | pubsub_sub | (topic: String, cb: fn) -> Void | Subscribes worker to distributed topic. |
| 355 | json_encode | (val: any) -> String | Serializes value to compact JSON. |
| 356 | json_decode | (raw: String) -> any | Parses JSON string into Lumex value. |
| 357 | toml_decode | (raw: String) -> Map<String, any> | Parses TOML config file. |
| 358 | yaml_decode | (raw: String) -> any | Parses YAML document. |
| 359 | csv_parse | (raw: String) -> List<List<String>> | Parses CSV rows. |
| 360 | csv_stringify | (rows: List<List<String>>) -> String | Serializes rows to CSV. |
| 361 | fs_read_str | (path: String) -> String | Reads UTF-8 file contents. |
| 362 | fs_write_str | (path: String, content: String) -> Void | Atomically writes UTF-8 file. |
| 363 | fs_read_bytes | (path: String) -> bytes | Reads binary file contents. |
| 364 | fs_write_bytes | (path: String, data: bytes) -> Void | Writes binary file contents. |
| 365 | fs_exists | (path: String) -> Bool | Checks if file or directory exists. |
| 366 | fs_mkdir | (path: String) -> Void | Creates directory recursively. |
| 367 | fs_list_dir | (path: String) -> List<String> | Lists directory entries. |
| 368 | fs_remove | (path: String) -> Void | Removes file or empty directory. |
| 369 | fs_copy | (src: String, dst: String) -> Void | Copies file from src to dst. |
| 370 | fs_move | (src: String, dst: String) -> Void | Moves/renames file. |
| 371 | watch_paths | (paths: List<String>, cb: fn) -> watcher | Watches files/folders for hot reload. |
| 372 | path_join | (parts: List<String>) -> String | Joins OS-normalized path segments. |
| 373 | path_ext | (path: String) -> String | Extracts file extension. |
| 374 | path_dir | (path: String) -> String | Returns parent directory path. |
| 375 | env_get | (key: String) -> String | Reads environment variable. |
| 376 | env_set | (key: String, val: String) -> Void | Sets process environment variable. |
| 377 | proc_exec | (cmd: String, args: List<String>) -> Map<String, any> | Runs subprocess and captures exit code + stdout. |
| 378 | grpc_call | (addr: String, method: String, req: bytes) -> bytes | Invokes unary gRPC service method. |
| 379 | graphql_exec | (schema: any, query: String, vars: map) -> String | Executes GraphQL query/mutation. |
| 380 | smtp_send | (cfg: map, to: String, subj: String, body: String) -> Bool | Sends transactional email via SMTP. |
| 381 | s3_put_obj | (bucket: String, key: String, data: bytes) -> Bool | Uploads object to S3-compatible storage. |
| 382 | s3_get_obj | (bucket: String, key: String) -> bytes | Downloads object from S3-compatible storage. |
| 383 | health_ok | () -> Map<String, any> | Builds standard readiness/liveness payload. |
| 384 | metrics_inc | (name: String, labels: map) -> Void | Increments Prometheus/OpenMetrics counter. |
| 385 | metrics_gauge | (name: String, val: Float) -> Void | Sets gauge metric value. |

**Domain 6: AI, Tensors, Embeddings, Vector Search, RAG & Voice Coding Agent (386–455)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 386 | tensor_zeros | (shape: List<Int>) -> tensor | Allocates zero-initialized N-D tensor. |
| 387 | tensor_ones | (shape: List<Int>) -> tensor | Allocates one-initialized N-D tensor. |
| 388 | tensor_from_list | (data: List<Float>, shape: List<Int>) -> tensor | Creates tensor from flat float buffer. |
| 389 | tensor_shape | (t: tensor) -> List<Int> | Returns tensor dimension sizes. |
| 390 | tensor_reshape | (t: tensor, shape: List<Int>) -> tensor | Reshapes tensor without copying. |
| 391 | tensor_add | (a: tensor, b: tensor) -> tensor | Element-wise tensor addition. |
| 392 | tensor_sub | (a: tensor, b: tensor) -> tensor | Element-wise tensor subtraction. |
| 393 | tensor_mul | (a: tensor, b: tensor) -> tensor | Element-wise Hadamard product. |
| 394 | tensor_matmul | (a: tensor, b: tensor) -> tensor | SIMD/BLAS accelerated matrix multiplication. |
| 395 | tensor_transpose | (t: tensor) -> tensor | Transposes 2D matrix. |
| 396 | tensor_softmax | (t: tensor, axis: Int) -> tensor | Computes numerically stable softmax. |
| 397 | tensor_relu | (t: tensor) -> tensor | Applies ReLU activation. |
| 398 | tensor_gelu | (t: tensor) -> tensor | Applies GELU activation. |
| 399 | tensor_norm | (t: tensor) -> Float | Computes L2 Euclidean norm. |
| 400 | vec_dot | (a: List<Float>, b: List<Float>) -> Float | SIMD dot product of two vectors. |
| 401 | vec_cosine_sim | (a: List<Float>, b: List<Float>) -> Float | Computes cosine similarity in [-1, 1]. |
| 402 | vec_l2_dist | (a: List<Float>, b: List<Float>) -> Float | Computes Euclidean L2 distance. |
| 403 | vec_normalize | (v: List<Float>) -> List<Float> | Unit-normalizes embedding vector. |
| 404 | vec_index_new | (dim: Int, metric: String) -> vec_idx | Creates HNSW in-memory/disk vector index. |
| 405 | vec_index_add | (idx: vec_idx, id: String, vec: List<Float>, meta: String) -> Void | Inserts vector + metadata into index. |
| 406 | vec_index_search | (idx: vec_idx, q: List<Float>, top_k: Int) -> List<map> | Finds top-K nearest neighbors. |
| 407 | vec_index_del | (idx: vec_idx, id: String) -> Bool | Removes vector entry by ID. |
| 408 | vec_index_save | (idx: vec_idx, path: String) -> Void | Persists vector index snapshot to disk. |
| 409 | vec_index_load | (path: String) -> vec_idx | Loads vector index snapshot. |
| 410 | doc_chunk_text | (text: String, size: Int, overlap: Int) -> List<String> | Splits documents into overlapping RAG chunks. |
| 411 | doc_chunk_code | (src: String, lang: String) -> List<map> | AST-aware code chunker for codebase indexing. |
| 412 | embed_text | (model: String, text: String) -> List<Float> | Generates dense embedding vector. |
| 413 | embed_batch | (model: String, texts: List<String>) -> List<List<Float>> | Batch-embeds multiple chunks efficiently. |
| 414 | llm_client_new | (provider: String, cfg: map) -> llm | Configures local/cloud LLM endpoint. |
| 415 | llm_complete | (client: llm, prompt: String) -> String | Generates text completion. |
| 416 | llm_chat | (client: llm, msgs: List<map>) -> String | Executes multi-turn chat completion. |
| 417 | llm_stream | (client: llm, msgs: List<map>, on_tok: fn) -> Void | Streams tokens incrementally to UI. |
| 418 | llm_json_schema | (client: llm, prompt: String, schema: String) -> map | Generates structured JSON matching schema. |
| 419 | rag_query | (idx: vec_idx, llm: llm, question: String, k: Int) -> map | Executes retrieve + rerank + grounded answer. |
| 420 | rerank_chunks | (query: String, chunks: List<String>) -> List<map> | Scores and reorders retrieved context chunks. |
| 421 | tokenizer_encode | (model: String, text: String) -> List<Int> | Encodes text into token IDs. |
| 422 | tokenizer_decode | (model: String, ids: List<Int>) -> String | Decodes token IDs back to text. |
| 423 | token_count | (model: String, text: String) -> Int | Counts exact tokens for context budgeting. |
| 424 | onnx_load | (model_path: String) -> onnx_sess | Loads local ONNX model for offline inference. |
| 425 | onnx_run | (sess: onnx_sess, inputs: Map<String, tensor>) -> map | Runs local ONNX forward pass. |
| 426 | speech_to_text | (audio: bytes, lang: String) -> String | Transcribes voice command audio to text. |
| 427 | text_to_speech | (text: String, voice: String) -> bytes | Synthesizes spoken audio response. |
| 428 | vad_detect | (pcm: bytes) -> Bool | Voice Activity Detection for hands-free coding. |
| 429 | agent_tool_reg | (name: String, desc: String, schema: String, f: fn) -> Void | Registers callable tool for AI coding agent. |
| 430 | agent_plan | (goal: String, context: String) -> List<String> | Generates step-by-step code edit plan. |
| 431 | agent_diff_apply | (file: String, unified_diff: String) -> Bool | Applies AST-checked patch to project file. |
| 432 | agent_repo_map | (root: String) -> String | Builds compact keyword map of user's project. |
| 433 | prompt_guard | (user_input: String) -> Bool | Detects prompt-injection patterns. |
| 434 | pii_redact | (text: String) -> String | Redacts emails, phones & secrets before LLM call. |
| 435 | eval_bleu | (ref: String, hyp: String) -> Float | Computes BLEU similarity score. |
| 436 | eval_exact | (ref: String, hyp: String) -> Bool | Checks normalized exact match. |
| 437 | img_resize | (img: bytes, w: Int, h: Int) -> bytes | Resizes image for vision model input. |
| 438 | img_to_tensor | (img: bytes) -> tensor | Converts RGB image into normalized tensor. |
| 439 | kmeans_fit | (vecs: List<List<Float>>, k: Int) -> List<List<Float>> | Clusters embeddings via K-Means. |
| 440 | pca_reduce | (vecs: List<List<Float>>, dims: Int) -> List<List<Float>> | Reduces vector dimensionality. |
| 441 | bm25_index | (docs: List<String>) -> bm25 | Builds lexical BM25 keyword index. |
| 442 | bm25_search | (idx: bm25, q: String, k: Int) -> List<map> | Performs lexical keyword search. |
| 443 | hybrid_search | (vec_res: List<map>, lex_res: List<map>) -> List<map> | Reciprocal Rank Fusion of dense + lexical hits. |
| 444 | guard_citation | (answer: String, sources: List<String>) -> Bool | Verifies answer claims exist in sources. |
| 445 | cache_semantic_get | (idx: vec_idx, q: List<Float>, thresh: Float) -> String | Returns cached LLM response for similar query. |
| 446 | cache_semantic_put | (idx: vec_idx, q: List<Float>, ans: String) -> Void | Stores semantic prompt-response pair. |
| 447 | ocr_extract | (img: bytes, lang: String) -> String | Extracts text from screenshot or document. |
| 448 | audio_resample | (pcm: bytes, src_hz: Int, dst_hz: Int) -> bytes | Resamples PCM audio stream. |
| 449 | classify_intent | (text: String, labels: List<String>) -> String | Zero-shot intent routing for voice/chat commands. |
| 450 | summarize_code | (src: String) -> String | Generates concise keyword & behavior summary. |
| 451 | explain_diag | (diag_json: String, src: String) -> String | Generates plain-language fix explanation for LSP. |
| 452 | suggest_tests | (fn_src: String) -> String | Generates unit test cases for function. |
| 453 | doc_gen_md | (module_path: String) -> String | Generates Markdown API docs from pub keywords. |
| 454 | graph_add_edge | (g: kgraph, src: String, rel: String, dst: String) -> Void | Adds relationship triple to knowledge graph. |
| 455 | graph_neighbors | (g: kgraph, node: String) -> List<map> | Queries connected entities in knowledge graph. |

**Domain 7: Security, Cryptography, Auth, RBAC & Input/URL Guards (456–515)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 456 | sha256 | (data: String) -> String | Computes hex-encoded SHA-256 digest. |
| 457 | sha512 | (data: String) -> String | Computes hex-encoded SHA-512 digest. |
| 458 | blake3 | (data: bytes) -> String | Computes ultra-fast BLAKE3 cryptographic hash. |
| 459 | hmac_sha256 | (key: String, msg: String) -> String | Computes HMAC-SHA256 authentication code. |
| 460 | const_time_eq | (a: String, b: String) -> Bool | Constant-time secret comparison preventing timing attacks. |
| 461 | csprng_bytes | (len: Int) -> bytes | Generates OS cryptographically secure random bytes. |
| 462 | uuid_v4 | () -> String | Generates random RFC-4122 UUID v4. |
| 463 | uuid_v7 | () -> String | Generates time-ordered monotonic UUID v7. |
| 464 | password_hash | (plain: String) -> String | Hashes password with Argon2id + random salt. |
| 465 | password_verify | (plain: String, hash: String) -> Bool | Verifies password against Argon2id hash. |
| 466 | aes_gcm_encrypt | (key32: bytes, plain: bytes) -> bytes | Encrypts data with AES-256-GCM authenticated cipher. |
| 467 | aes_gcm_decrypt | (key32: bytes, cipher: bytes) -> bytes | Decrypts and verifies AES-256-GCM ciphertext. |
| 468 | chacha20_encrypt | (key32: bytes, plain: bytes) -> bytes | Encrypts data with ChaCha20-Poly1305. |
| 469 | chacha20_decrypt | (key32: bytes, cipher: bytes) -> bytes | Decrypts ChaCha20-Poly1305 ciphertext. |
| 470 | ed25519_keygen | () -> Map<String, String> | Generates Ed25519 public/private keypair. |
| 471 | ed25519_sign | (priv_key: String, msg: bytes) -> String | Signs payload using Ed25519 private key. |
| 472 | ed25519_verify | (pub_key: String, msg: bytes, sig: String) -> Bool | Verifies Ed25519 digital signature. |
| 473 | jwt_sign | (claims: map, secret: String, ttl_s: Int) -> String | Signs JWT access token. |
| 474 | token_verify | (token: String, secret: String) -> Map<String, any> | Verifies signature & expiry of bearer token. |
| 475 | totp_generate | (secret_b32: String) -> String | Generates 6-digit RFC-6238 2FA TOTP code. |
| 476 | totp_verify | (secret_b32: String, code: String) -> Bool | Verifies 2FA TOTP code with clock skew window. |
| 477 | role_has | (user_roles: List<String>, role: String) -> Bool | Checks if user holds required RBAC role. |
| 478 | perm_allow | (role: String, resource: String, action: String) -> Bool | Evaluates RBAC/ABAC permission policy. |
| 479 | rate_allow | (key: String, max_req: Int, window_s: Int) -> Bool | Token-bucket/sliding-window rate limiter. |
| 480 | csrf_token_new | (session_id: String) -> String | Generates bound anti-CSRF token. |
| 481 | csrf_token_ok | (session_id: String, token: String) -> Bool | Validates anti-CSRF token. |
| 482 | is_email | (s: String) -> Bool | Validates RFC-5322 email format. |
| 483 | is_alnum | (s: String) -> Bool | Checks alphanumeric characters only. |
| 484 | is_uuid | (s: String) -> Bool | Validates canonical UUID string. |
| 485 | url_is_safe | (url: String) -> Bool | Blocks SSRF private IPs, file:// and unsafe schemes. |
| 486 | path_is_safe | (rel_path: String) -> Bool | Blocks directory traversal (../) and null bytes. |
| 487 | html_escape | (raw: String) -> String | Escapes <, >, &, quotes to prevent XSS. |
| 488 | sql_ident_safe | (ident: String) -> Bool | Validates safe SQL identifier characters. |
| 489 | secret_redact | (text: String) -> String | Masks API keys, tokens & passwords in logs. |
| 490 | vault_get | (secret_name: String) -> String | Fetches secret from OS keychain / KMS. |
| 491 | vault_set | (secret_name: String, val: String) -> Void | Stores secret securely in OS keychain. |
| 492 | tls_pin_verify | (host: String, spki_sha256: String) -> Bool | Verifies TLS certificate public-key pin. |
| 493 | audit_emit | (event: String, actor: String, detail: String) -> Void | Writes tamper-evident security audit record. |
| 494 | base64_encode | (data: bytes) -> String | Encodes bytes to standard Base64. |
| 495 | base64_decode | (b64: String) -> bytes | Decodes Base64 string to bytes. |
| 496 | hex_encode | (data: bytes) -> String | Encodes bytes to lowercase hex. |
| 497 | hex_decode | (hex: String) -> bytes | Decodes hex string to bytes. |
| 498 | kdf_pbkdf2 | (pass: String, salt: bytes, iters: Int) -> bytes | Derives cryptographic key via PBKDF2-HMAC-SHA256. |
| 499 | kdf_hkdf | (ikm: bytes, salt: bytes, info: String) -> bytes | Derives subkeys via HKDF-SHA256. |
| 500 | cors_headers | (origin: String, methods: List<String>) -> Map<String, String> | Generates strict CORS response headers. |
| 501 | csp_header | (policy: Map<String, String>) -> String | Builds Content-Security-Policy header string. |
| 502 | ip_in_cidr | (ip: String, cidr: String) -> Bool | Checks if IPv4/IPv6 address falls in CIDR range. |
| 503 | sanitize_filename | (name: String) -> String | Strips unsafe OS filesystem characters. |
| 504 | oauth_pkce_pair | () -> Map<String, String> | Generates OAuth2 PKCE verifier & S256 challenge. |
| 505 | webhook_verify | (secret: String, sig: String, body: bytes) -> Bool | Verifies signed incoming webhook payload. |
| 506 | session_create | (user_id: String, ttl_s: Int) -> String | Creates server-side session token. |
| 507 | session_revoke | (token: String) -> Void | Immediately revokes active session. |
| 508 | passkey_challenge | (rp_id: String) -> Map<String, any> | Creates WebAuthn/Passkey registration challenge. |
| 509 | passkey_verify | (resp_json: String) -> Bool | Verifies WebAuthn/Passkey assertion. |
| 510 | sandbox_check | (cap: String) -> Bool | Checks granted capability in plugin/WASM sandbox. |
| 511 | checksum_crc32 | (data: bytes) -> Int | Computes fast hardware CRC32 checksum. |
| 512 | compress_zstd | (data: bytes, level: Int) -> bytes | Compresses bytes with Zstandard. |
| 513 | decompress_zstd | (data: bytes) -> bytes | Decompresses Zstandard payload. |
| 514 | compress_gzip | (data: bytes) -> bytes | Compresses bytes with Gzip. |
| 515 | decompress_gzip | (data: bytes) -> bytes | Decompresses Gzip payload. |

**Domain 8: Embedded/IoT Hardware, Compiler/LSP Diagnostics, Profiling & Packaging (516–600)**

| # | Keyword name | Signature | Purpose & Behavior |
| --- | --- | --- | --- |
| 516 | gpio_mode | (pin: Int, mode: String) -> Void | Configures GPIO pin (input/output/pullup). |
| 517 | gpio_write | (pin: Int, high: Bool) -> Void | Drives digital GPIO pin high or low. |
| 518 | gpio_read | (pin: Int) -> Bool | Reads digital GPIO pin state. |
| 519 | gpio_irq_on | (pin: Int, edge: String, cb: fn) -> Void | Attaches hardware interrupt handler on pin edge. |
| 520 | pwm_init | (ch: Int, freq_hz: Int) -> Void | Initializes hardware PWM channel. |
| 521 | pwm_duty | (ch: Int, duty_pct: Float) -> Void | Sets PWM duty cycle percentage [0.0..100.0]. |
| 522 | adc_read_mv | (ch: Int) -> Int | Reads calibrated ADC voltage in millivolts. |
| 523 | dac_write_mv | (ch: Int, mv: Int) -> Void | Outputs analog DAC voltage in millivolts. |
| 524 | i2c_open | (bus: Int, freq_hz: Int) -> i2c_bus | Opens I2C master bus. |
| 525 | i2c_write | (bus: i2c_bus, addr: Int, data: bytes) -> Bool | Writes bytes to I2C peripheral. |
| 526 | i2c_read | (bus: i2c_bus, addr: Int, len: Int) -> bytes | Reads bytes from I2C peripheral. |
| 527 | spi_open | (bus: Int, freq_hz: Int, mode: Int) -> spi_bus | Opens SPI bus. |
| 528 | spi_xfer | (bus: spi_bus, tx: bytes) -> bytes | Performs full-duplex SPI transfer. |
| 529 | uart_open | (port: Int, baud: Int) -> uart | Opens UART serial port. |
| 530 | uart_write | (u: uart, data: bytes) -> Int | Writes bytes over UART. |
| 531 | uart_read | (u: uart, max_len: Int) -> bytes | Reads available bytes from UART. |
| 532 | can_send | (bus: Int, frame_id: Int, data: bytes) -> Bool | Transmits CAN-bus industrial/automotive frame. |
| 533 | can_recv | (bus: Int) -> Map<String, any> | Receives CAN-bus frame. |
| 534 | ble_scan_start | (timeout_ms: Int) -> List<map> | Scans nearby Bluetooth Low Energy peripherals. |
| 535 | ble_gatt_read | (dev_id: String, uuid: String) -> bytes | Reads BLE GATT characteristic. |
| 536 | ble_gatt_write | (dev_id: String, uuid: String, val: bytes) -> Bool | Writes BLE GATT characteristic. |
| 537 | mqtt_connect | (broker: String, client_id: String) -> mqtt | Connects to MQTT IoT broker. |
| 538 | mqtt_pub | (m: mqtt, topic: String, payload: String, qos: Int) -> Bool | Publishes IoT telemetry message. |
| 539 | mqtt_sub | (m: mqtt, topic: String, cb: fn) -> Void | Subscribes to MQTT control topic. |
| 540 | wdt_init | (timeout_ms: Int) -> Void | Enables hardware watchdog timer. |
| 541 | wdt_feed | () -> Void | Resets hardware watchdog timer. |
| 542 | deep_sleep_ms | (ms: Int) -> Void | Enters ultra-low-power MCU deep sleep. |
| 543 | ota_verify_fw | (fw: bytes, pub_key: String) -> Bool | Verifies signed Over-The-Air firmware image. |
| 544 | ota_apply_fw | (fw: bytes) -> Void | Flashes verified firmware partition. |
| 545 | log_debug | (msg: String) -> Void | Emits structured debug log. |
| 546 | log_info | (msg: String) -> Void | Emits structured info log. |
| 547 | log_warn | (msg: String) -> Void | Emits structured warning log. |
| 548 | log_err | (msg: String) -> Void | Emits structured error log. |
| 549 | trace_span | (name: String) -> span | Starts optional performance profiling span. |
| 550 | trace_end | (sp: span) -> Int | Ends profiling span and returns elapsed us. |
| 551 | bench_run | (name: String, iters: Int, f: fn) -> Map<String, Float> | Runs micro-benchmark and reports p50/p99 latency. |
| 552 | diag_emit | (file: String, line: Int, col: Int, msg: String) -> Void | Emits LSP error/warning diagnostic. |
| 553 | diag_quickfix | (file: String, line: Int, title: String, edit: String) -> Void | Registers right-click context menu Quick-Fix. |
| 554 | ast_parse | (src: String) -> ast | Parses .lumex source into typed AST. |
| 555 | ast_format | (src: String, max_col: Int) -> String | Formats .lumex code with canonical AST-safe wrapping. |
| 556 | ast_keywords | (src: String) -> List<map> | Extracts outline keywords for IDE & AI agent. |
| 557 | type_check_file | (path: String) -> List<map> | Runs full type & ownership check on file. |
| 558 | tree_shake_plan | (entry: String) -> List<String> | Computes reachable keywords for --min-size build. |
| 559 | sim_start | (profile: String, fps: Int) -> sim_id | Launches multi-platform emulator profile. |
| 560 | sim_set_device | (sim: sim_id, device: String) -> Void | Switches device preset in live emulator. |
| 561 | sim_rotate | (sim: sim_id, orient: String) -> Void | Toggles portrait/landscape orientation. |
| 562 | sim_set_net | (sim: sim_id, mode: String) -> Void | Simulates 5G, WiFi, 3G, or Offline mode. |
| 563 | sim_screenshot | (sim: sim_id, out_png: String) -> Void | Captures pixel-accurate emulator screenshot. |
| 564 | pkg_apk | (out_path: String, min_size: Bool) -> Bool | Packages standalone Android APK artifact. |
| 565 | pkg_aab | (out_path: String, min_size: Bool) -> Bool | Packages Android App Bundle artifact. |
| 566 | pkg_xcframework | (out_path: String, min_size: Bool) -> Bool | Packages iOS/macOS bundle artifact. |
| 567 | pkg_win_exe | (out_path: String, min_size: Bool) -> Bool | Packages standalone Windows .exe/.msi binary. |
| 568 | pkg_linux_bin | (out_path: String, min_size: Bool) -> Bool | Packages standalone Linux ELF/AppImage binary. |
| 569 | pkg_macos_app | (out_path: String, min_size: Bool) -> Bool | Packages macOS .app bundle. |
| 570 | pkg_harmony_hap | (out_path: String, min_size: Bool) -> Bool | Packages HarmonyOS .hap bundle. |
| 571 | pkg_embedded_fw | (out_path: String, target_mcu: String) -> Bool | Builds zero-GC embedded firmware image. |
| 572 | pkg_web_bundle | (out_dir: String, min_size: Bool) -> Bool | Builds optimized WebAssembly + static web bundle. |
| 573 | plugin_load | (so_or_wasm: String) -> plugin | Loads native Rust FFI or sandboxed WASM plugin. |
| 574 | plugin_call | (p: plugin, fn_name: String, arg: String) -> String | Invokes exported plugin function. |
| 575 | test_run_all | (dir: String) -> Map<String, Int> | Executes all *_test.lumex test suites. |
| 576 | test_mock_fn | (target: String, stub: fn) -> Void | Registers mock handler during unit tests. |
| 577 | test_reset_mocks | () -> Void | Clears all active test mocks. |
| 578 | doc_tutorial_list | (lang: String) -> List<map> | Fetches localized step-by-step tutorial lessons. |
| 579 | playground_run | (code: String, platform: String) -> Map<String, any> | Compiles & runs playground snippet with UI preview. |
| 580 | ide_open_file | (path: String, line: Int) -> Void | Opens file at line in Electron or Web IDE. |
| 581 | ide_terminal_exec | (tab_id: String, cmd: String) -> Void | Executes command in IDE multi-tab terminal. |
| 582 | ide_status_msg | (text: String) -> Void | Updates IDE status bar indicator. |
| 583 | cli_args | () -> List<String> | Returns command-line arguments passed to app. |
| 584 | cli_flag | (name: String) -> String | Parses named --flag value from CLI. |
| 585 | exit_code | (code: Int) -> Void | Exits process cleanly with status code. |
| 586 | os_name | () -> String | Returns host OS name (windows/linux/macos). |
| 587 | os_arch | () -> String | Returns CPU architecture (x86_64/aarch64/riscv64). |
| 588 | home_dir | () -> String | Returns current user home directory. |
| 589 | temp_dir | () -> String | Returns OS temporary directory path. |
| 590 | sdk_version | () -> String | Returns Lumex SDK version string. |
| 591 | sdk_check_update | () -> Map<String, any> | Checks for newer Lumex SDK release. |
| 592 | license_tier | () -> String | Returns active IDE/SDK edition (Community/Pro/Team). |
| 593 | cloud_sync_push | (workspace_id: String) -> Bool | Syncs local workspace to Cloud SaaS workspace. |
| 594 | cloud_sync_pull | (workspace_id: String) -> Bool | Pulls remote Cloud SaaS workspace changes. |
| 595 | hotkey_bind | (combo: String, cb: fn) -> Void | Registers desktop/web keyboard shortcut. |
| 596 | drag_drop_on | (node_id: String, cb: fn) -> Void | Handles external file drag-and-drop onto UI. |
| 597 | qr_encode | (text: String) -> bytes | Generates QR code PNG/SVG image bytes. |
| 598 | qr_decode | (img: bytes) -> String | Decodes QR code payload from image. |
| 599 | pdf_export_html | (html: String, out_pdf: String) -> Bool | Renders clean PDF report from HTML/template. |
| 600 | std_prelude_ready | () -> Bool | Verifies all 600 Lumex runtime keywords are linked. |
