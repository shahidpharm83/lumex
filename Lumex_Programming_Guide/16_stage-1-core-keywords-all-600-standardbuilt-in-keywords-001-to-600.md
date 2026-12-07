# Stage 1: Core Keywords & All 600 Standard/Built-in Keywords (001 to 600)

> **Historical alternate catalog - not a third numbering.** This Stage 1 list (`alloc`, `free`, `panic`, ...) is an early blueprint that duplicates the 001-600 range with different names. It is superseded by Section 5 (001-600) and Section 7 (601-1200). Do not cite Stage 1 and Section 5 as two separate 600-keyword catalogs. Canonical core syntax and type names are in [DECISIONS.md](DECISIONS.md).

## 1.1 Core Reserved Keywords & Structural Primitives

**Visibility & Modularity:** module declares the current module; import brings required modules or keywords into scope; public, private, and restricted define visibility.

**Bindings & State:** const declares a compile-time constant, let declares an immutable binding, var declares a mutable binding, and store/state/action/reduce/view define reactive state and updates.

- **Functions & Returns:** fn defines a function, and return exits the function with an optional value or Result.

**Control Flow:** if, else, while, for, in, match, break, and continue provide branching, iteration, pattern matching, and loop control.

**Core Domain, Transaction, and AI Blocks:** class, extends, super, and self define object-oriented structures; tx and insert define transactional data operations; model, train, and infer define AI/ML workflows. UI and platform constructs remain non-core unless separately standardized.

**Core Primitive & Collection Types:** Bool, Int, Float, String, Array<T>, List<T>, Map<K, V>, Result<T, E>, and null use the Edition 2.0 spellings and capitalization.

## 1.2 All 600 Standard/Built-in Keywords (30 Categories x 20 Keywords)

Each keyword below is exposed as a standard library / runtime built-in function or helper in .lumex programs so user identifiers remain collision-free and unused keywords can be tree-shaken.

## 001–020: Core Runtime, Memory & Diagnostics

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 1 | alloc | Allocate raw memory buffer of given byte size | let buf = alloc(1024) |
| 2 | free | Free allocated memory buffer | free(buf) |
| 3 | realloc | Resize existing memory buffer | buf = realloc(buf, 2048) |
| 4 | mem_zero | Zero-fill a memory region | mem_zero(buf, 1024) |
| 5 | mem_copy | Copy bytes from source to destination | mem_copy(dst, src, 64) |
| 6 | mem_usage | Query current memory usage in bytes | let used = mem_usage() |
| 7 | sizeof | Get byte size of type or value | let sz = sizeof(BatchItem) |
| 8 | alignof | Get alignment requirement of type | let al = alignof(BatchItem) |
| 9 | panic | Abort execution safely on unrecoverable error | panic("Unrecoverable state") |
| 10 | log_info | Emit informational log message | log_info("Server started") |
| 11 | log_warn | Emit warning log message | log_warn("High queue depth") |
| 12 | log_err | Emit error log message | log_err("DB timeout") |
| 13 | log_debug | Emit debug log message | log_debug("Frame time: 3.1ms") |
| 14 | trace_span | Begin named performance trace span | let sp = trace_span("query_batches") |
| 15 | trace_end | End active performance trace span | trace_end(sp) |
| 16 | clock_ms | Get monotonic clock in milliseconds | let t0 = clock_ms() |
| 17 | clock_us | Get monotonic clock in microseconds | let t1 = clock_us() |
| 18 | sleep_ms | Sleep current task for N milliseconds | sleep_ms(50) |
| 19 | env_get | Read environment variable value | let port = env_get("PORT") |
| 20 | args_get | Get CLI arguments list | let argv = args_get() |

## 021–040: String, Text & Byte / Buffer Operations

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 21 | str_len | Return length of string | let n = str_len(code) |
| 22 | str_trim | Trim leading and trailing whitespace | let clean = str_trim(raw) |
| 23 | str_upper | Convert string to uppercase | let hi = str_upper("ok") |
| 24 | str_lower | Convert string to lowercase | let lo = str_lower("BATCH") |
| 25 | str_split | Split string by delimiter into list | let parts = str_split(line, ",") |
| 26 | str_join | Join list of strings with separator | let out = str_join(parts, "-") |
| 27 | str_contains | Check if substring exists | let has = str_contains(msg, "ERR") |
| 28 | str_starts_with | Check prefix match | let ok = str_starts_with(hdr, "Bearer ") |
| 29 | str_ends_with | Check suffix match | let is_lx = str_ends_with(f, ".lumex") |
| 30 | str_replace | Replace occurrences of substring | let rep = str_replace(s, "a", "b") |
| 31 | str_slice | Extract slice from start to end index | let sub = str_slice(s, 0, 5) |
| 32 | str_find | Find index of substring | let pos = str_find(s, ":") |
| 33 | str_to_int | Parse string into integer | let val = str_to_int("42") |
| 34 | str_to_float | Parse string into floating-point number | let f = str_to_float("12.5") |
| 35 | bytes_new | Create new byte buffer of length N | let b = bytes_new(64) |
| 36 | bytes_len | Get byte buffer length | let blen = bytes_len(b) |
| 37 | bytes_to_hex | Encode bytes as hex string | let hx = bytes_to_hex(b) |
| 38 | hex_to_bytes | Decode hex string into byte buffer | let raw = hex_to_bytes("0a1b") |
| 39 | base64_encode | Encode string/bytes to Base64 | let enc = base64_encode("hi") |
| 40 | base64_decode | Decode Base64 string | let dec = base64_decode(enc) |

## 041–060: Collections, Maps & Data Structures

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 41 | list_new | Create new dynamic list | let items = list_new() |
| 42 | list_push | Append item to list | list_push(items, 10) |
| 43 | list_pop | Pop and return last item from list | let last = list_pop(items) |
| 44 | list_get | Get element at index | let v = list_get(items, 0) |
| 45 | list_set | Set element at index | list_set(items, 0, 99) |
| 46 | list_len | Get number of elements in list | let cnt = list_len(items) |
| 47 | list_clear | Remove all elements from list | list_clear(items) |
| 48 | list_sort | Sort list ascending or descending | list_sort(items, "asc") |
| 49 | list_filter | Filter list elements by predicate | let evens = list_filter(items, is_even) |
| 50 | list_map | Map list elements through function | let doubled = list_map(items, dbl) |
| 51 | map_new | Create new key-value map | let cfg = map_new() |
| 52 | map_put | Insert or update key-value pair in map | map_put(cfg, "env", "prod") |
| 53 | map_get | Lookup value by key in map | let env = map_get(cfg, "env") |
| 54 | map_has | Check if key exists in map | let exists = map_has(cfg, "env") |
| 55 | map_remove | Delete key from map | map_remove(cfg, "env") |
| 56 | set_new | Create new unique set | let tags = set_new() |
| 57 | set_add | Add unique element to set | set_add(tags, "urgent") |
| 58 | set_has | Check membership in set | let in_set = set_has(tags, "urgent") |
| 59 | queue_new | Create FIFO queue | let q = queue_new() |
| 60 | stack_new | Create LIFO stack | let st = stack_new() |

## 061–080: Concurrency, Sync, Channels & Timers

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 61 | spawn | Spawn concurrent task/job | spawn(() => { run_job() }) |
| 62 | await | Await result of task handle | let out = await(task_handle) |
| 63 | ui_commit | Commit UI/state update safely on main/UI loop | ui_commit(() => { refresh_ui() }) |
| 64 | worker_pool | Create worker pool with N threads | let wp = worker_pool(4) |
| 65 | worker_submit | Submit task to worker pool | worker_submit(wp, parse_csv) |
| 66 | chan_new | Create bounded message channel | let ch = chan_new(32) |
| 67 | chan_send | Send message into channel | chan_send(ch, msg) |
| 68 | chan_recv | Receive message from channel | let msg = chan_recv(ch) |
| 69 | mutex_new | Create mutual exclusion lock | let mx = mutex_new() |
| 70 | mutex_lock | Acquire mutex lock | mutex_lock(mx) |
| 71 | mutex_unlock | Release mutex lock | mutex_unlock(mx) |
| 72 | rwlock_new | Create read-write lock | let rwl = rwlock_new() |
| 73 | atomic_inc | Atomically increment integer | atomic_inc(counter_ptr) |
| 74 | atomic_load | Atomically load integer value | let v = atomic_load(counter_ptr) |
| 75 | every_ms | Schedule repeating timer every N ms | let tid = every_ms(1000, tick) |
| 76 | after_ms | Schedule one-shot timer after N ms | let tid = after_ms(500, toast) |
| 77 | cancel_timer | Cancel active timer by ID | cancel_timer(tid) |
| 78 | task_cancel | Cancel running task handle | task_cancel(task_handle) |
| 79 | barrier_wait | Wait at synchronization barrier | barrier_wait(bar) |
| 80 | yield_now | Yield scheduler timeslice | yield_now() |

## 081–100: Database, ORM, Pool & Migrations

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 81 | db_connect | Connect to SQL database/pool | let db = db_connect("pgsql", uri) |
| 82 | db_close | Close database connection/pool | db_close(db) |
| 83 | db_ping | Verify database liveness | let ok = db_ping(db) |
| 84 | db_tx | Execute transactional block | db_tx(db, (tx) => { save(tx) }) |
| 85 | tx_commit | Commit active transaction | tx_commit(tx) |
| 86 | tx_rollback | Rollback active transaction | tx_rollback(tx) |
| 87 | tx_savepoint | Create transaction savepoint | let sp = tx_savepoint(tx, "s1") |
| 88 | orm_query | Start typed ORM query for model | orm_query(db, BatchRecord) |
| 89 | orm_insert | Insert model record into DB | orm_insert(db, rec) |
| 90 | orm_update | Update matching model records | orm_update(db, BatchRecord) |
| 91 | orm_delete | Delete matching model records | orm_delete(db, BatchRecord) |
| 92 | orm_find_by_id | Find single model record by ID | let row = orm_find_by_id(db, BatchRecord, 1) |
| 93 | orm_count | Count records matching query | let n = orm_count(db, BatchRecord) |
| 94 | orm_paginate | Fetch paginated records by page and size | let rows = orm_paginate(db, BatchRecord, 1, 20) |
| 95 | db_migrate_up | Apply pending DB schema migrations | db_migrate_up(db, "./migrations") |
| 96 | db_migrate_down | Roll back N DB migrations | db_migrate_down(db, 1) |
| 97 | nosql_connect | Connect to NoSQL database | let ns = nosql_connect(uri, "app_db") |
| 98 | doc_insert | Insert document into NoSQL collection | doc_insert(ns, "logs", doc) |
| 99 | doc_find | Query documents from NoSQL collection | doc_find(ns, "logs") |
| 100 | doc_upsert | Upsert document by ID in NoSQL collection | doc_upsert(ns, "logs", "id1", doc) |

## 101–120: Networking, HTTP, WebSocket & API

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 101 | http_get | Perform HTTP GET request | let res = http_get(url) |
| 102 | http_post | Perform HTTP POST request | let res = http_post(url, body) |
| 103 | http_put | Perform HTTP PUT request | let res = http_put(url, body) |
| 104 | http_patch | Perform HTTP PATCH request | let res = http_patch(url, body) |
| 105 | http_delete | Perform HTTP DELETE request | let res = http_delete(url) |
| 106 | http_server | Create HTTP server bound to host/port | let srv = http_server("0.0.0.0", 8080) |
| 107 | http_listen | Start listening on HTTP server | http_listen(srv) |
| 108 | http_json | Build JSON HTTP response | return http_json(200, payload) |
| 109 | http_text | Build plain-text HTTP response | return http_text(200, "OK") |
| 110 | hdr_get | Read header value by name | let h = hdr_get(req, "Authorization") |
| 111 | hdr_set | Set response header value | hdr_set(res, "X-App", "Lumex") |
| 112 | query_param | Read URL query parameter | let p = query_param(req, "page") |
| 113 | json_parse | Parse JSON string into dynamic/map value | let obj = json_parse(raw_json) |
| 114 | json_stringify | Serialize value to JSON string | let txt = json_stringify(obj) |
| 115 | json_decode | Decode JSON into typed contract/model | let dto = json_decode(raw, BatchListResponse) |
| 116 | ws_connect | Open WebSocket client connection | let ws = ws_connect("wss://host/ws") |
| 117 | ws_send | Send frame over WebSocket | ws_send(ws, "ping") |
| 118 | ws_recv | Receive frame from WebSocket | let m = ws_recv(ws) |
| 119 | net_online | Check network availability | let on = net_online() |
| 120 | url_encode | URL-encode query/path string | let q = url_encode("batch 01") |

## 121–140: Filesystem, Storage & Serialization

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 121 | fs_read_text | Read UTF-8 text from file path | let txt = fs_read_text("notes.txt") |
| 122 | fs_write_text | Write UTF-8 text to file path | fs_write_text("notes.txt", "Hello") |
| 123 | fs_append_text | Append text to file | fs_append_text("app.log", "line\n") |
| 124 | fs_read_bytes | Read raw bytes from file | let b = fs_read_bytes("model.bin") |
| 125 | fs_write_bytes | Write raw bytes to file | fs_write_bytes("out.bin", b) |
| 126 | fs_exists | Check whether file or directory exists | let ok = fs_exists("lumex.toml") |
| 127 | fs_remove | Delete file at path | fs_remove("temp.cache") |
| 128 | fs_mkdir | Create directory recursively | fs_mkdir("build/out") |
| 129 | fs_list_dir | List entries inside directory | let files = fs_list_dir("src") |
| 130 | path_join | Join path segments safely | let p = path_join("src", "main.lumex") |
| 131 | path_ext | Extract file extension | let ext = path_ext("a.lumex") |
| 132 | local_read_str | Read string from local KV storage | let tok = local_read_str("token", "") |
| 133 | local_write_str | Write string to local KV storage | local_write_str("token", "abc") |
| 134 | local_read_u32 | Read u32 from local KV storage | let n = local_read_u32("cnt", 0) |
| 135 | local_write_u32 | Write u32 to local KV storage | local_write_u32("cnt", 5) |
| 136 | local_remove | Remove key from local KV storage | local_remove("token") |
| 137 | csv_parse | Parse CSV text into rows | let rows = csv_parse(csv_txt) |
| 138 | csv_stringify | Format rows into CSV string | let out = csv_stringify(rows) |
| 139 | toml_parse | Parse TOML configuration text | let cfg = toml_parse(toml_txt) |
| 140 | compress_zlib | Compress byte buffer with zlib | let z = compress_zlib(raw) |

## 141–160: UI Layout, Widgets, Input & 240Hz Animation

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 141 | view_root | Define root view and FPS/VSync cap | view_root(fps_cap: 240) { ... } |
| 142 | stack_col | Vertical stack layout container | stack_col(gap: 8.0) { ... } |
| 143 | stack_row | Horizontal row layout container | stack_row(gap: 8.0) { ... } |
| 144 | split_row | Proportionally split row layout | split_row(gap: 10.0) { ... } |
| 145 | panel | Padded container panel | panel(pad: 12.0) { ... } |
| 146 | scroll_box | Scrollable container viewport | scroll_box { ... } |
| 147 | list | Virtualized/recycled list widget | list(items: rows, recycle: true) { ... } |
| 148 | label | Text label widget | label("Ready", size: 14.0) |
| 149 | btn | Interactive button widget | btn("Save", on_tap: save_fn) |
| 150 | input | Text input field widget | input(value: mutv_txt, hint: "Code") |
| 151 | toggle | Switch toggle widget | toggle(checked: mutv_flag) |
| 152 | checkbox | Checkbox widget | checkbox(checked: mutv_ok) |
| 153 | slider | Range slider widget | slider(value: mutv_vol, min: 0.0, max: 1.0) |
| 154 | image | Image/asset widget | image("assets/logo.png") |
| 155 | spacer | Spacing element | spacer(height: 16.0) |
| 156 | modal | Modal overlay dialog container | modal(open: show_dlg) { ... } |
| 157 | anim_ease | Eased animation interpolation helper | anim_ease(0.0, 1.0, 120, "cubic_out") |
| 158 | view_width | Query current viewport width | let w = view_width() |
| 159 | view_height | Query current viewport height | let h = view_height() |
| 160 | mount_screen | Mount root screen into runtime | mount_screen(BatchDashboardScreen) |

## 161–180: Security, Crypto, Auth & Validation

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 161 | sha256 | Compute SHA-256 digest | let h = sha256("password") |
| 162 | hmac_sha256 | Compute HMAC-SHA256 signature | let sig = hmac_sha256(key, msg) |
| 163 | rand_bytes | Generate cryptographically random bytes | let rnd = rand_bytes(32) |
| 164 | rand_u32 | Generate random u32 in range | let id = rand_u32(1000, 9999) |
| 165 | uuid_v4 | Generate UUID v4 string | let uid = uuid_v4() |
| 166 | token_sign | Sign token payload with secret | let tok = token_sign(claims, sec) |
| 167 | token_verify | Verify signed token integrity/expiry | let info = token_verify(tok, sec) |
| 168 | pw_hash | Hash password securely | let pwh = pw_hash(raw_pw) |
| 169 | pw_verify | Verify password against hash | let ok = pw_verify(raw_pw, pwh) |
| 170 | aes_encrypt | Encrypt payload with AES | let ct = aes_encrypt(key, plain) |
| 171 | aes_decrypt | Decrypt AES ciphertext | let pt = aes_decrypt(key, ct) |
| 172 | sanitize_html | Sanitize untrusted HTML input | let safe = sanitize_html(raw_in) |
| 173 | regex_match | Match string against regex pattern | let m = regex_match("^[A-Z0-9-]+$", code) |
| 174 | rate_allow | Check rate-limit allowance for key | let ok = rate_allow(ip, 100, 60) |
| 175 | redact_secret | Redact sensitive secrets from logs | let clean = redact_secret(hdr) |
| 176 | url_is_safe | Validate outbound URL against SSRF | let safe = url_is_safe(target_url) |
| 177 | path_is_safe | Validate relative path against traversal | let safe = path_is_safe(rel_path) |
| 178 | crc32 | Compute fast CRC32 checksum | let crc = crc32(bytes_data) |
| 179 | jwt_decode_claims | Decode token claims payload | let cl = jwt_decode_claims(tok) |
| 180 | audit_emit | Emit structured security/audit event | audit_emit("BATCH_CREATE", user_id) |

## 181–200: Math, GPU / Compute & SDK / CLI Helpers

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 181 | abs | Absolute value of number | let a = abs(-15) |
| 182 | min | Minimum of two values | let m = min(10, 25) |
| 183 | max | Maximum of two values | let mx = max(10, 25) |
| 184 | clamp | Clamp value within [min, max] | let c = clamp(fps, 30, 240) |
| 185 | lerp | Linear interpolation between two values | let v = lerp(0.0, 1.0, 0.5) |
| 186 | floor | Floor float to integer boundary | let f = floor(3.9) |
| 187 | ceil | Ceiling float to integer boundary | let c = ceil(3.1) |
| 188 | round | Round float to nearest integer | let r = round(3.6) |
| 189 | sqrt | Square root of number | let s = sqrt(16.0) |
| 190 | pow | Exponentiation power function | let p = pow(2.0, 8.0) |
| 191 | sin | Sine trigonometric function | let s = sin(angle) |
| 192 | cos | Cosine trigonometric function | let c = cos(angle) |
| 193 | gpu_draw | Submit GPU shader/scene draw call | gpu_draw("unlit_grid", rot_y: 0.5) |
| 194 | gpu_buffer_new | Allocate GPU buffer | let gb = gpu_buffer_new(4096) |
| 195 | tensor_new | Create numeric tensor | let t = tensor_new([1, 64]) |
| 196 | sim_launch | Launch All-in-One emulator profile | sim_launch("phone_6_7", 240) |
| 197 | ide_launch | Launch Lumex IDE on workspace | ide_launch(".") |
| 198 | hot_reload_apply | Apply hot reload patch preserving state | hot_reload_apply(patch) |
| 199 | tree_shake | Prune unreachable AST/module nodes | let slim = tree_shake(ast, graph) |
| 200 | noop | No-op placeholder hook | noop(0) |

## 201–220: Date, Time, Calendar & Scheduling

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 201 | now_unix_sec | Current Unix epoch time in seconds | let ts = now_unix_sec() |
| 202 | now_unix_ms | Current Unix epoch time in milliseconds | let tms = now_unix_ms() |
| 203 | date_today_iso | Today date in ISO YYYY-MM-DD format | let d = date_today_iso() |
| 204 | time_format_iso | Format timestamp as ISO-8601 string | let s = time_format_iso(ts) |
| 205 | time_parse_iso | Parse ISO date/time string to timestamp | let ts = time_parse_iso("2026-11-24") |
| 206 | add_days | Add/subtract days to timestamp | let due = add_days(ts, 7) |
| 207 | add_seconds | Add seconds to timestamp | let exp = add_seconds(ts, 3600) |
| 208 | diff_ms | Difference in ms between two timestamps | let dt = diff_ms(t1, t0) |
| 209 | tz_offset_min | Local timezone offset in minutes | let off = tz_offset_min() |
| 210 | cron_next_run | Compute next run timestamp from cron | let nxt = cron_next_run("0 * * * *") |
| 211 | uptime_ms | Runtime uptime in milliseconds | let up = uptime_ms() |
| 212 | fps_current | Read current rendered FPS | let fps = fps_current() |
| 213 | frame_budget_us | Compute frame budget in us for target Hz | let bud = frame_budget_us(240) |
| 214 | deadline_new | Create timeout deadline handle | let dl = deadline_new(1500) |
| 215 | deadline_expired | Check if deadline has expired | let done = deadline_expired(dl) |
| 216 | backoff_ms | Calculate exponential retry backoff ms | let wait = backoff_ms(attempt, 100) |
| 217 | jitter_ms | Apply random jitter to delay | let jw = jitter_ms(wait, 25) |
| 218 | month_days | Number of days in year/month | let days = month_days(2026, 2) |
| 219 | weekday_num | Day of week (0-6) | let wd = weekday_num(ts) |
| 220 | sleep_until_ms | Sleep until target epoch ms | sleep_until_ms(target_ms) |

## 221–240: Device, Sensors, OS & Platform Capabilities

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 221 | platform_name | Current runtime platform identifier | let p = platform_name() |
| 222 | platform_init | Initialize platform adapter layer | platform_init("android") |
| 223 | os_version | Query OS version string | let osv = os_version() |
| 224 | cpu_cores | Query available CPU core count | let cores = cpu_cores() |
| 225 | ram_total_mb | Total system RAM in MB | let ram = ram_total_mb() |
| 226 | ram_free_mb | Free system RAM in MB | let free = ram_free_mb() |
| 227 | battery_pct | Battery percentage (0-100) | let bat = battery_pct() |
| 228 | is_charging | Whether device is currently charging | let chg = is_charging() |
| 229 | haptic_tap | Trigger haptic feedback | haptic_tap("light") |
| 230 | clipboard_get | Read text from system clipboard | let clip = clipboard_get() |
| 231 | clipboard_set | Write text to system clipboard | clipboard_set("B-2026") |
| 232 | safe_area_top | Top safe-area inset in dp | let top = safe_area_top() |
| 233 | safe_area_bottom | Bottom safe-area inset in dp | let bot = safe_area_bottom() |
| 234 | screen_dpi | Display DPI density | let dpi = screen_dpi() |
| 235 | orientation_get | Current screen orientation | let ori = orientation_get() |
| 236 | locale_get | Current active locale code | let loc = locale_get() |
| 237 | open_url | Open external URL/browser | open_url("https://example.com") |
| 238 | share_text | Invoke system share sheet | share_text("Report ready") |
| 239 | perm_check | Check runtime permission status | let ok = perm_check("storage") |
| 240 | perm_request | Request runtime permission | perm_request("notifications") |

## 241–260: State, Reactive Signals & Store Utilities

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 241 | signal_new | Create reactive signal holding value | let sig = signal_new(0) |
| 242 | signal_get | Read reactive signal value | let v = signal_get(sig) |
| 243 | signal_set | Update reactive signal value | signal_set(sig, 5) |
| 244 | computed_new | Create derived computed value | let tot = computed_new(calc_total) |
| 245 | effect_watch | Run side-effect when dependencies change | effect_watch(sig, on_change) |
| 246 | batch_updates | Batch multiple state mutations in one tick | batch_updates(() => { apply_all() }) |
| 247 | mark_dirty | Mark UI/component node dirty for next frame | mark_dirty(node_id) |
| 248 | store_reset | Reset store state to initial defaults | store_reset(BatchUiStore) |
| 249 | store_snapshot | Capture snapshot of store state | let snap = store_snapshot(BatchUiStore) |
| 250 | store_restore | Restore store state from snapshot | store_restore(BatchUiStore, snap) |
| 251 | emit | Emit named event with payload | emit("batch_synced", code) |
| 252 | on_event | Subscribe handler to named event | on_event("batch_synced", handle_ev) |
| 253 | off_event | Unsubscribe event listener by ID | off_event("batch_synced", sub_id) |
| 254 | bind_value | Bind input value to reactive state | bind_value(mutv_query) |
| 255 | debounce_fn | Debounce function invocation by N ms | let deb = debounce_fn(search, 200) |
| 256 | throttle_fn | Throttle function invocation by N ms | let thr = throttle_fn(on_scroll, 16) |
| 257 | undo_push | Push state onto undo history stack | undo_push(hist, state_val) |
| 258 | undo_pop | Pop previous state from undo history | let prev = undo_pop(hist) |
| 259 | scope_dispose | Dispose all resources tied to scope ID | scope_dispose(scope_id) |
| 260 | keep_alive | Keep view/component alive by condition | keep_alive(screen_id, true) |

## 261–280: Advanced ORM, Query Builders & Schema Tools

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 261 | q_filter | Add filter condition to ORM query | q = q_filter(q, cond) |
| 262 | q_filter_if | Conditionally add filter if flag true | q = q_filter_if(flag, q, cond) |
| 263 | q_order_by | Order query results by column and direction | q = q_order_by(q, "id", "desc") |
| 264 | q_limit | Limit max rows returned by query | q = q_limit(q, 50) |
| 265 | q_offset | Skip N rows in query | q = q_offset(q, 20) |
| 266 | q_cursor | Apply cursor pagination | q = q_cursor(q, last_id, 25) |
| 267 | q_include | Include related child/parent records | q = q_include(q, "steps") |
| 268 | q_select_cols | Select explicit subset of columns | q = q_select_cols(q, ["id", "code"]) |
| 269 | q_first | Execute query and return first record | let one = q_first(q) |
| 270 | q_all | Execute query and return all records | let list = q_all(q) |
| 271 | orm_bulk_insert | Batch insert multiple model rows | orm_bulk_insert(db, BatchRecord, rows) |
| 272 | orm_upsert | Insert or update model record | orm_upsert(db, BatchRecord, rec) |
| 273 | orm_soft_delete | Mark record deleted_at timestamp | orm_soft_delete(db, BatchRecord, id) |
| 274 | orm_restore | Restore soft-deleted record | orm_restore(db, BatchRecord, id) |
| 275 | orm_aggregate | Run sum/avg/min/max aggregate | let tot = orm_aggregate(q, "sum", "qty") |
| 276 | orm_group_by | Group query by columns | q = orm_group_by(q, ["code"]) |
| 277 | orm_join | Join related model table | q = orm_join(q, BatchStepLog, on) |
| 278 | orm_explain | Inspect query execution plan | let plan = orm_explain(q) |
| 279 | db_schema_diff | Diff current models against live DB schema | let diff = db_schema_diff(db, models) |
| 280 | db_seed_run | Execute seed scripts/fixtures | db_seed_run(db, "./seeds") |

## 281–300: Web API, Routing, Middleware & Server Runtime

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 281 | router_new | Create HTTP router instance | let r = router_new() |
| 282 | route_get | Register HTTP GET route handler | route_get(r, "/items", get_fn) |
| 283 | route_post | Register HTTP POST route handler | route_post(r, "/items", post_fn) |
| 284 | route_put | Register HTTP PUT route handler | route_put(r, "/items/:id", put_fn) |
| 285 | route_patch | Register HTTP PATCH route handler | route_patch(r, "/items/:id", patch_fn) |
| 286 | route_del | Register HTTP DELETE route handler | route_del(r, "/items/:id", del_fn) |
| 287 | route_group | Group routes with prefix and middleware | route_group(r, "/api/v1", mw) |
| 288 | mw_chain | Compose middleware pipeline | let h = mw_chain([auth, val, hnd]) |
| 289 | path_param | Extract route path parameter | let id = path_param(req, "id") |
| 290 | body_bytes | Read raw request body bytes | let b = body_bytes(req) |
| 291 | body_json | Parse JSON request body | let d = body_json(req) |
| 292 | resp_status | Set HTTP response status code | resp_status(res, 201) |
| 293 | resp_cookie_set | Set cookie on HTTP response | resp_cookie_set(res, "sid", val) |
| 294 | req_cookie_get | Read cookie from HTTP request | let sid = req_cookie_get(req, "sid") |
| 295 | cors_allow | Configure CORS headers | cors_allow(res, "*") |
| 296 | http_client_new | Create configured HTTP client | let cli = http_client_new(3000) |
| 297 | http_multipart | Send multipart/form-data request | let r = http_multipart(url, fields) |
| 298 | sse_send | Send Server-Sent Event chunk | sse_send(stream, ev_txt) |
| 299 | srv_shutdown | Gracefully shut down HTTP server | srv_shutdown(srv) |
| 300 | health_ok | Return standard health-check response | return health_ok("healthy") |

## 301–320: UI Styling, Typography, Accessibility & Gestures

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 301 | color_hex | Parse hex color string to color value | let c = color_hex("#0F62FE") |
| 302 | color_rgba | Construct RGBA color value | let c = color_rgba(0, 0, 0, 128) |
| 303 | radius_set | Set corner border radius in dp | radius_set(8.0) |
| 304 | border_set | Set border width and color | border_set(1.0, "#D0D7DE") |
| 305 | shadow_set | Set elevation/shadow style | shadow_set(4.0, "#00000022") |
| 306 | font_load | Load font asset from path | let f = font_load("assets/inter.ttf") |
| 307 | font_weight | Set font weight style | font_weight("bold") |
| 308 | text_align | Set horizontal text alignment | text_align("center") |
| 309 | text_max_lines | Set max lines and overflow mode | text_max_lines(2, "ellipsis") |
| 310 | badge | Render compact status/count badge | badge("NEW") |
| 311 | card | Card surface container | card(pad: 14.0) { ... } |
| 312 | divider | Visual separator line | divider(thickness: 1.0) |
| 313 | spinner | Loading spinner widget | spinner(size: 24.0) |
| 314 | tabs | Tab bar navigation widget | tabs(tabs_list, active_idx) |
| 315 | gesture_swipe | Attach swipe gesture handler | gesture_swipe(on_swipe_fn) |
| 316 | gesture_long_press | Attach long-press gesture handler | gesture_long_press(on_hold_fn) |
| 317 | focus_request | Request focus on widget/input | focus_request(input_id) |
| 318 | a11y_label | Set accessibility label for screen readers | a11y_label(btn, "Submit form") |
| 319 | a11y_role | Set accessibility semantic role | a11y_role(btn, "button") |
| 320 | grid | Grid layout container | grid(cols: 2, gap: 10.0) { ... } |

## 321–340: Audio, Media, Image & Camera / Stream

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 321 | img_decode | Decode encoded image bytes | let img = img_decode(bytes_buf) |
| 322 | img_size | Get image width and height | let sz = img_size(img) |
| 323 | img_resize | Resize image to target dimensions | let out = img_resize(img, 256, 256) |
| 324 | img_crop | Crop rectangular region from image | let sub = img_crop(img, 0, 0, 100, 100) |
| 325 | audio_ctx_new | Create audio engine context at sample rate | let actx = audio_ctx_new(48000) |
| 326 | audio_load | Load audio clip/buffer from path | let snd = audio_load("assets/chime.wav") |
| 327 | audio_play | Play audio clip in context | audio_play(actx, snd) |
| 328 | audio_stop | Stop playing audio voice | audio_stop(actx, voice_id) |
| 329 | audio_gain | Set master/channel gain | audio_gain(actx, 0.8) |
| 330 | audio_fft | Compute FFT spectrum bins from PCM | let bins = audio_fft(pcm_buf, 1024) |
| 331 | pcm_rms | Compute RMS loudness of PCM buffer | let rms = pcm_rms(pcm_buf) |
| 332 | pcm_mix | Mix source PCM into destination PCM | pcm_mix(dst_pcm, src_pcm, 0.5) |
| 333 | media_probe | Inspect media duration and metadata | let info = media_probe("clip.mp4") |
| 334 | canvas_2d_new | Create 2D drawing canvas | let c2d = canvas_2d_new(800, 600) |
| 335 | canvas_line | Draw line segment on 2D canvas | canvas_line(c2d, 0.0, 0.0, 100.0, 100.0) |
| 336 | canvas_rect | Draw rectangle on 2D canvas | canvas_rect(c2d, 10.0, 10.0, 80.0, 40.0) |
| 337 | canvas_circle | Draw circle on 2D canvas | canvas_circle(c2d, 50.0, 50.0, 25.0) |
| 338 | canvas_clear | Clear 2D canvas surface | canvas_clear(c2d) |
| 339 | cam_open | Open camera stream handle | let cam = cam_open("back") |
| 340 | cam_close | Close active camera stream | cam_close(cam) |

## 341–360: AI / ML, Tensor, Vector & Numerics

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 341 | tensor_zeros | Create zero-initialized tensor | let z = tensor_zeros([2, 3]) |
| 342 | tensor_ones | Create one-initialized tensor | let o = tensor_ones([2, 3]) |
| 343 | tensor_shape | Get tensor shape dimensions | let sh = tensor_shape(t) |
| 344 | tensor_add | Element-wise tensor addition | let s = tensor_add(a, b) |
| 345 | tensor_mul | Element-wise/matrix tensor multiplication | let m = tensor_mul(a, b) |
| 346 | tensor_dot | Compute dot product of vectors | let d = tensor_dot(v1, v2) |
| 347 | tensor_norm | Compute L2 norm of vector | let n = tensor_norm(vec) |
| 348 | cosine_sim | Compute cosine similarity between vectors | let sim = cosine_sim(e1, e2) |
| 349 | softmax | Compute softmax probability distribution | let probs = softmax(logits) |
| 350 | argmax | Index of maximum element | let idx = argmax(probs) |
| 351 | model_load | Load local inference model weights/graph | let mdl = model_load("models/tiny.bin") |
| 352 | model_infer | Run model inference on input tensor | let out = model_infer(mdl, inp) |
| 353 | model_unload | Release model resources | model_unload(mdl) |
| 354 | tokenize_text | Tokenize text into token IDs | let toks = tokenize_text("hello") |
| 355 | detokenize_ids | Detokenize token IDs into text | let txt = detokenize_ids(toks) |
| 356 | vec_index_add | Insert embedding vector into index | vec_index_add(idx, "doc1", emb) |
| 357 | vec_index_search | Search top-K nearest vectors | let hits = vec_index_search(idx, q_emb, 5) |
| 358 | quant_i8 | Quantize float array to int8 | let q = quant_i8(f_arr) |
| 359 | dequant_i8 | Dequantize int8 array to float | let f = dequant_i8(q_arr, scale) |
| 360 | device_gpu_avail | Check GPU compute availability | let ok = device_gpu_avail() |

## 361–380: Compiler, AST, Parser & LSP Internals

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 361 | lex_file | Lex source file into tokens | let toks = lex_file("src/main.lumex") |
| 362 | lex_string | Lex source string into tokens | let toks = lex_string(src_code) |
| 363 | parse_tokens | Parse tokens into AST | let ast = parse_tokens(toks) |
| 364 | ast_dump | Serialize AST for debugging | let s = ast_dump(ast) |
| 365 | build_module_graph | Build module dependency graph | let g = build_module_graph(ast, true) |
| 366 | detect_cycles | Detect circular imports in graph | let cyc = detect_cycles(g) |
| 367 | type_and_borrow_check | Run type, ownership, and lifetime check | let chk = type_and_borrow_check(ast, g) |
| 368 | diag_emit | Emit compiler/linter diagnostic | diag_emit(file, line, col, "Type mismatch") |
| 369 | dce_pass | Run dead code elimination pass | let clean_ast = dce_pass(ast) |
| 370 | emit_llvm_mlir | Emit MLIR/LLVM IR for target | let ok = emit_llvm_mlir(ast, "linux") |
| 371 | emit_wasm | Emit WebAssembly artifact | let ok = emit_wasm(ast, "build/app.wasm") |
| 372 | link_native | Link object files into native binary | let ok = link_native(objs, out_bin) |
| 373 | strip_binary | Strip debug keywords from binary | strip_binary(out_bin) |
| 374 | binary_size_bytes | Get binary size in bytes | let sz = binary_size_bytes(out_bin) |
| 375 | lsp_keywords | Extract outline keywords from AST | let syms = lsp_keywords(ast) |
| 376 | lsp_completions | Compute autocomplete items at cursor | let list = lsp_completions(doc, pos) |
| 377 | lsp_hover | Compute hover type/doc at cursor | let tip = lsp_hover(doc, pos) |
| 378 | fmt_source | Format .lumex source code canonically | let fmt = fmt_source(src_code) |
| 379 | lint_modular | Lint file granularity and modularity rules | let war = lint_modular(ast, 250) |
| 380 | cache_key_hash | Compute incremental/hot-reload cache key | let k = cache_key_hash(file_path, src) |

## 381–400: Testing, Benchmarking, Telemetry & Packaging

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 381 | test_case | Register unit/integration test case | test_case("math_add", test_add) |
| 382 | expect_eq | Assert two values are equal | expect_eq(got, want) |
| 383 | expect_true | Assert boolean condition is true | expect_true(ok) |
| 384 | expect_ne | Assert two values are not equal | expect_ne(a, b) |
| 385 | bench_run | Run benchmark loop over callable | let r = bench_run("sort_1k", 1000, fn_s) |
| 386 | bench_ns_per_op | Average nanoseconds per operation | let ns = bench_ns_per_op(r) |
| 387 | mock_fn | Create mock function returning preset value | let m = mock_fn("ok") |
| 388 | fixture_setup | Run test fixture setup callback | fixture_setup(seed_db) |
| 389 | fixture_teardown | Run test fixture cleanup callback | fixture_teardown(clean_db) |
| 390 | metric_inc | Increment counter telemetry metric | metric_inc("api_requests", 1) |
| 391 | metric_gauge | Set gauge telemetry metric | metric_gauge("active_conns", 12) |
| 392 | metric_hist | Record histogram sample (e.g. frame us) | metric_hist("frame_us", 3200) |
| 393 | pkg_apk | Package Android build artifact | pkg_apk(build_cfg, "build/app.apk") |
| 394 | pkg_xcframework | Package iOS build bundle | pkg_xcframework(build_cfg, "build/ios") |
| 395 | pkg_exe | Package Windows executable | pkg_exe(build_cfg, "build/app.exe") |
| 396 | pkg_appimage | Package portable Linux binary | pkg_appimage(build_cfg, "build/app") |
| 397 | pkg_web_bundle | Package Web/WASM bundle | pkg_web_bundle(build_cfg, "build/web") |
| 398 | sim_set_profile | Switch emulator device profile | sim_set_profile("dual_fold") |
| 399 | sim_set_net | Simulate network condition in emulator | sim_set_net("offline") |
| 400 | exit | Exit process with status code | exit(0) |

## 401–420: Bitwise, Numeric & Linear Algebra Helpers

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 401 | bit_and | Bitwise AND of integers | let m = bit_and(flags, 0x0F) |
| 402 | bit_or | Bitwise OR of integers | let m = bit_or(flags, 0x01) |
| 403 | bit_xor | Bitwise XOR of integers | let m = bit_xor(a, b) |
| 404 | bit_not | Bitwise NOT inversion | let inv = bit_not(mask) |
| 405 | shl | Bitwise left shift | let s = shl(1, 4) |
| 406 | shr | Bitwise right shift | let s = shr(32, 2) |
| 407 | popcount | Count set (1) bits in integer | let n = popcount(0b1011) |
| 408 | clz | Count leading zero bits | let z = clz(16) |
| 409 | ctz | Count trailing zero bits | let z = ctz(16) |
| 410 | rotl | Rotate bits left | let r = rotl(x, 3) |
| 411 | rotr | Rotate bits right | let r = rotr(x, 3) |
| 412 | is_nan | Check if float is NaN | let bad = is_nan(val) |
| 413 | is_inf | Check if float is infinite | let inf = is_inf(val) |
| 414 | sign_f32 | Sign of f32 (-1.0, 0.0, 1.0) | let sg = sign_f32(dx) |
| 415 | atan2 | Two-argument arctangent atan2(y, x) | let ang = atan2(dy, dx) |
| 416 | deg_to_rad | Degrees to radians | let rad = deg_to_rad(90.0) |
| 417 | rad_to_deg | Radians to degrees | let deg = rad_to_deg(1.57) |
| 418 | mat4_identity | Create 4x4 identity matrix | let m = mat4_identity() |
| 419 | mat4_mul | Multiply two 4x4 matrices | let out = mat4_mul(a, b) |
| 420 | vec3_cross | Cross product of two 3D vectors | let c = vec3_cross(u, v) |

## 421–440: Cache, Queue, PubSub & Messaging

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 421 | cache_new | Create bounded in-memory cache | let c = cache_new(512) |
| 422 | cache_put | Put key-value into cache with TTL ms | cache_put(c, "k1", val, 60000) |
| 423 | cache_get | Get value from cache | let v = cache_get(c, "k1") |
| 424 | cache_evict | Evict key from cache | cache_evict(c, "k1") |
| 425 | cache_clear | Clear all entries from cache | cache_clear(c) |
| 426 | pubsub_new | Create Pub/Sub event broker | let bus = pubsub_new() |
| 427 | pubsub_sub | Subscribe handler to topic | pubsub_sub(bus, "sync.done", fn_h) |
| 428 | pubsub_pub | Publish message to topic | pubsub_pub(bus, "sync.done", ev) |
| 429 | pubsub_unsub | Unsubscribe topic listener | pubsub_unsub(bus, sub_id) |
| 430 | job_q_new | Create named job queue | let jq = job_q_new("sync_q") |
| 431 | job_q_enqueue | Enqueue job payload | job_q_enqueue(jq, payload) |
| 432 | job_q_dequeue | Dequeue next job item | let job = job_q_dequeue(jq) |
| 433 | job_q_ack | Acknowledge completed job | job_q_ack(jq, job.id) |
| 434 | job_q_nack | Negative-ack failed job for retry/DLQ | job_q_nack(jq, job.id) |
| 435 | dlq_list | List dead-letter queue jobs | let dead = dlq_list(jq) |
| 436 | ringbuf_new | Create lock-free ring buffer | let rb = ringbuf_new(1024) |
| 437 | ringbuf_write | Write item to ring buffer | let ok = ringbuf_write(rb, item) |
| 438 | ringbuf_read | Read item from ring buffer | let item = ringbuf_read(rb) |
| 439 | semaphore_new | Create counting semaphore | let sem = semaphore_new(4) |
| 440 | semaphore_rel | Release semaphore permit | semaphore_rel(sem) |

## 441–460: Offline Sync, Conflict Resolution & Storage

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 441 | sync_queue_push | Push offline mutation to sync queue | sync_queue_push(op_item) |
| 442 | sync_queue_peek | Peek next pending sync operation | let op = sync_queue_peek() |
| 443 | sync_queue_pop | Pop completed sync operation | sync_queue_pop(op.id) |
| 444 | sync_queue_count | Count pending offline sync items | let n = sync_queue_count() |
| 445 | sync_run_now | Trigger immediate sync flush | let ok = sync_run_now(api_url) |
| 446 | conflict_lww | Resolve conflict via Last-Write-Wins | let win = conflict_lww(loc, rem) |
| 447 | conflict_merge | Field-level conflict merge | let mrg = conflict_merge(loc, rem) |
| 448 | version_inc | Increment record version number | let v2 = version_inc(v1) |
| 449 | etag_compute | Compute ETag digest for payload | let et = etag_compute(payload) |
| 450 | delta_build | Compute delta patch between states | let d = delta_build(old_s, new_s) |
| 451 | delta_apply | Apply delta patch to state | let ns = delta_apply(old_s, d) |
| 452 | sqlite_open | Open local embedded SQLite store | let ldb = sqlite_open("local.db") |
| 453 | sqlite_exec | Execute SQL statement on local DB | sqlite_exec(ldb, sql_txt) |
| 454 | kv_open | Open persistent local key-value store | let kv = kv_open("app_kv") |
| 455 | kv_set_bytes | Store byte slice in KV store | kv_set_bytes(kv, "snap", b) |
| 456 | kv_get_bytes | Read byte slice from KV store | let b = kv_get_bytes(kv, "snap") |
| 457 | snapshot_save | Persist runtime state snapshot to disk | snapshot_save("state.bin") |
| 458 | snapshot_load | Restore state snapshot from disk | let ok = snapshot_load("state.bin") |
| 459 | vacuum_store | Compact/vacuum local storage DB | vacuum_store(ldb) |
| 460 | storage_quota_mb | Available local storage quota in MB | let sp = storage_quota_mb() |

## 461–480: Validation, Schema, Parsing & Formatting

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 461 | is_email | Validate email syntax | let ok = is_email(addr) |
| 462 | is_url | Validate URL syntax | let ok = is_url(link) |
| 463 | is_uuid | Validate UUID format | let ok = is_uuid(uid) |
| 464 | is_ipv4 | Validate IPv4 address format | let ok = is_ipv4(ip_str) |
| 465 | is_numeric | Check if string contains only digits | let ok = is_numeric(pin) |
| 466 | is_alpha | Check if string is alphabetic | let ok = is_alpha(tag) |
| 467 | is_alnum | Check if string is alphanumeric | let ok = is_alnum(code) |
| 468 | len_between | Check length within [min, max] | let ok = len_between(s, 3, 20) |
| 469 | num_between | Check number within [min, max] | let ok = num_between(q, 1, 100) |
| 470 | schema_validate | Validate object against schema | let r = schema_validate(obj, schema) |
| 471 | xml_parse | Parse XML document string | let doc = xml_parse(xml_txt) |
| 472 | xml_stringify | Serialize XML tree to string | let txt = xml_stringify(doc) |
| 473 | yaml_parse | Parse YAML configuration text | let cfg = yaml_parse(yaml_txt) |
| 474 | ini_parse | Parse INI configuration text | let sec = ini_parse(ini_txt) |
| 475 | fmt_num_comma | Format number with thousands commas | let s = fmt_num_comma(125000) |
| 476 | fmt_bytes_human | Format bytes as KB/MB/GB | let s = fmt_bytes_human(2048576) |
| 477 | fmt_duration_ms | Format ms duration human-readably | let s = fmt_duration_ms(4160) |
| 478 | template_render | Render string template with variables | let out = template_render(tpl, vars) |
| 479 | slugify | Convert text into URL slug | let sl = slugify("Batch Report 01") |
| 480 | strip_ctrl_chars | Remove ASCII/Unicode control chars | let cl = strip_ctrl_chars(raw) |

## 481–500: UI Navigation, Forms, Tables & Dialogs

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 481 | nav_push | Push new screen onto navigation stack | nav_push(DetailScreen) |
| 482 | nav_pop | Pop current screen from stack | nav_pop() |
| 483 | nav_replace | Replace current screen on stack | nav_replace(HomeScreen) |
| 484 | nav_can_pop | Check if back navigation is possible | let ok = nav_can_pop() |
| 485 | form_new | Create form state container | let frm = form_new() |
| 486 | form_set_err | Attach validation error to form field | form_set_err(frm, "code", "Required") |
| 487 | form_clear_err | Clear error on form field | form_clear_err(frm, "code") |
| 488 | form_is_valid | Check if form has no errors | let ok = form_is_valid(frm) |
| 489 | form_reset | Reset form fields and errors | form_reset(frm) |
| 490 | table | Tabular data grid widget | table(cols, rows, row_h: 40.0) |
| 491 | dropdown | Dropdown select widget | dropdown(opts, selected_idx) |
| 492 | radio | Radio button widget | radio("Active", selected: true) |
| 493 | progress_bar | Progress bar widget | progress_bar(pct: 0.75) |
| 494 | snackbar | Transient snackbar notification | snackbar("Saved locally") |
| 495 | dialog_confirm | Confirmation dialog helper | dialog_confirm("Delete item?", on_ok) |
| 496 | drawer | Slide-out navigation drawer | drawer(open: is_open) { ... } |
| 497 | tooltip | Hover/long-press tooltip widget | tooltip(btn, "Refresh batches") |
| 498 | viewport_clamp | Clamp dimension within viewport | let w = viewport_clamp(raw_w) |
| 499 | hit_test | Hit-test widget node at (x, y) | let id = hit_test(x, y) |
| 500 | ui_dirty_count | Count of UI nodes dirtied in frame | let n = ui_dirty_count() |

## 501–520: Graphics, Shaders, 240Hz Pipeline & Compositor

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 501 | shader_compile | Compile vertex/fragment shader | let sh = shader_compile(src) |
| 502 | shader_bind | Bind compiled shader program | shader_bind(sh) |
| 503 | tex_create_2d | Create 2D GPU texture | let tx = tex_create_2d(512, 512) |
| 504 | tex_upload | Upload pixel buffer to texture | tex_upload(tx, rgba_bytes) |
| 505 | tex_destroy | Destroy GPU texture resource | tex_destroy(tx) |
| 506 | rt_create | Create offscreen render target | let rt = rt_create(1280, 720) |
| 507 | rt_bind | Bind offscreen render target | rt_bind(rt) |
| 508 | clear_color | Set clear RGBA color | clear_color(0.08, 0.09, 0.12, 1.0) |
| 509 | scissor_push | Push scissor clip rectangle | scissor_push(0.0, 0.0, 300.0, 200.0) |
| 510 | scissor_pop | Pop scissor clip rectangle | scissor_pop() |
| 511 | transform_push | Push transform matrix onto stack | transform_push(mat) |
| 512 | transform_pop | Pop transform matrix from stack | transform_pop() |
| 513 | instanced_draw | Draw N instances in one call | instanced_draw(mesh, count) |
| 514 | vsync_wait | Wait for next display vsync signal | vsync_wait() |
| 515 | frame_begin | Mark start of render frame | frame_begin(frame_idx) |
| 516 | frame_end | Finish and present render frame | frame_end() |
| 517 | frame_time_us | Last frame duration in microseconds | let us = frame_time_us() |
| 518 | jank_count | Total frames exceeding budget | let j = jank_count() |
| 519 | layer_cache_set | Hint static layer caching | layer_cache_set(layer_id, true) |
| 520 | compositor_stats | Read compositor runtime metrics | let st = compositor_stats() |

## 521–540: Auth, RBAC, Session & Audit Security

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 521 | session_create | Create authenticated user session | let sid = session_create(user_id) |
| 522 | session_get | Lookup session by ID | let s = session_get(sid) |
| 523 | session_revoke | Revoke/invalidate session | session_revoke(sid) |
| 524 | role_has | Check if user holds role | let ok = role_has(user, "qa_lead") |
| 525 | perm_allow | Check permission for resource/action | let ok = perm_allow(user, "batch", "write") |
| 526 | csrf_token_new | Generate anti-CSRF token | let ct = csrf_token_new(sid) |
| 527 | csrf_verify | Verify anti-CSRF token | let ok = csrf_verify(sid, ct) |
| 528 | otp_generate | Generate N-digit one-time code | let otp = otp_generate(6) |
| 529 | otp_verify | Verify one-time code | let ok = otp_verify(ref_id, code) |
| 530 | key_derive | Derive cryptographic key from secret | let k = key_derive(pass, salt) |
| 531 | cert_pin_check | Verify TLS certificate pin | let ok = cert_pin_check(host, pin) |
| 532 | mask_email | Mask email address for display | let m = mask_email("a@b.com") |
| 533 | mask_phone | Mask phone number for display | let m = mask_phone("01700000000") |
| 534 | ip_allowlist | Check IP against allowlist | let ok = ip_allowlist(ip, allow_list) |
| 535 | ip_blocklist | Check IP against blocklist | let blk = ip_blocklist(ip, block_list) |
| 536 | nonce_check_once | Reject replayed nonce values | let ok = nonce_check_once(nonce) |
| 537 | sig_verify_ed25519 | Verify Ed25519 signature | let ok = sig_verify_ed25519(pk, msg, sig) |
| 538 | vault_get_secret | Fetch secret from vault/env provider | let sec = vault_get_secret("JWT_KEY") |
| 539 | sec_header_apply | Apply standard security HTTP headers | sec_header_apply(res) |
| 540 | tamper_check | Verify payload integrity checksum | let ok = tamper_check(data, expected_h) |

## 541–560: Micro / Embedded / IoT & Resource-Constrained Mode

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 541 | gpio_mode | Configure GPIO pin mode | gpio_mode(pin_num, "output") |
| 542 | gpio_write | Write digital high/low state to GPIO | gpio_write(pin_num, 1) |
| 543 | gpio_read | Read digital state from GPIO | let v = gpio_read(pin_num) |
| 544 | pwm_write | Set PWM duty cycle on pin | pwm_write(pin_num, 128) |
| 545 | adc_read | Read analog ADC channel value | let raw = adc_read(ch_num) |
| 546 | i2c_write | Write bytes over I2C bus | i2c_write(bus_id, addr, buf) |
| 547 | i2c_read | Read bytes from I2C bus | let b = i2c_read(bus_id, addr, 4) |
| 548 | spi_transfer | Full-duplex SPI transfer | let rx = spi_transfer(bus_id, tx_buf) |
| 549 | uart_write | Write bytes to UART serial port | uart_write(uart_id, "AT\r\n") |
| 550 | uart_read | Read line/bytes from UART port | let line = uart_read(uart_id) |
| 551 | wdt_feed | Feed/reset hardware watchdog timer | wdt_feed() |
| 552 | low_power_sleep | Enter low-power sleep for N ms | low_power_sleep(200) |
| 553 | arena_new | Create linear memory arena | let ar = arena_new(65536) |
| 554 | arena_alloc | Allocate from memory arena | let p = arena_alloc(ar, 128) |
| 555 | arena_reset | Bulk-reset memory arena | arena_reset(ar) |
| 556 | heap_free_bytes | Query remaining heap bytes | let rem = heap_free_bytes() |
| 557 | stack_hwm_bytes | Query stack high-water mark bytes | let hwm = stack_hwm_bytes() |
| 558 | ble_adv_start | Start BLE advertising beacon | ble_adv_start("LumexNode") |
| 559 | mqtt_publish | Publish message to MQTT topic | mqtt_publish(cli, "sensors/t", msg) |
| 560 | reboot_soft | Trigger soft system/device reboot | reboot_soft() |

## 561–580: i18n, Localization, Search & Indexing

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 561 | i18n_load | Load translation table for locale | i18n_load("bn", "locales/bn.json") |
| 562 | i18n_set_lang | Switch active locale language | i18n_set_lang("bn") |
| 563 | tr | Translate key using active locale | let lbl = tr("btn.refresh") |
| 564 | tr_plural | Translate pluralized key by count | let txt = tr_plural("items", n) |
| 565 | rtl_is_active | Check if RTL layout is active | let rtl = rtl_is_active() |
| 566 | idx_create | Create in-memory search index | let ix = idx_create() |
| 567 | idx_put | Index document text under key | idx_put(ix, "101", "Batch A") |
| 568 | idx_search | Search index matching query | let hits = idx_search(ix, "Batch") |
| 569 | idx_remove | Remove document from search index | idx_remove(ix, "101") |
| 570 | fuzzy_match | Compute fuzzy match score | let sc = fuzzy_match("bch", "batch") |
| 571 | levenshtein_dist | Compute Levenshtein edit distance | let d = levenshtein_dist("cat", "cut") |
| 572 | sort_by_key | Sort list by key extractor function | let s = sort_by_key(list, get_id) |
| 573 | group_by_key | Group list items by key property | let g = group_by_key(list, "role") |
| 574 | unique_by_key | Deduplicate list by key property | let u = unique_by_key(list, "code") |
| 575 | chunk_list | Split list into fixed-size chunks | let ch = chunk_list(list, 25) |
| 576 | flatten_list | Flatten nested list one level | let fl = flatten_list(nested) |
| 577 | zip_lists | Zip two lists into pairs | let zp = zip_lists(keys, vals) |
| 578 | find_index | Find index of first matching item | let idx = find_index(list, pred) |
| 579 | any_match | Check if any item matches predicate | let ok = any_match(list, pred) |
| 580 | all_match | Check if all items match predicate | let ok = all_match(list, pred) |

## 581–600: IDE, Project Scaffolding, Plugin & Release Tools

| # | Keyword | Purpose | Example |
| --- | --- | --- | --- |
| 581 | proj_init | Scaffold fullstack multi-platform project | proj_init("my_app", "fullstack") |
| 582 | proj_verify | Verify project structure and config | let ok = proj_verify(".") |
| 583 | mod_audit | Audit module sizes and dependencies | let rep = mod_audit("src") |
| 584 | dep_graph_dot | Export dependency graph in DOT format | let dot = dep_graph_dot(graph) |
| 585 | watch_paths | Start file watcher on paths | let w = watch_paths(["src", "shared"]) |
| 586 | watch_next_ev | Wait for next filesystem change event | let ev = watch_next_ev(w) |
| 587 | ide_open_file | Open file at line in IDE editor | ide_open_file("src/main.lumex", 10) |
| 588 | ide_set_panel | Focus IDE panel (console/profiler/tree) | ide_set_panel("profiler") |
| 589 | ide_status_msg | Update IDE status bar message | ide_status_msg("240Hz Ready") |
| 590 | sim_list_devices | List available simulator device profiles | let devs = sim_list_devices() |
| 591 | sim_screenshot | Capture screenshot from simulator | sim_screenshot("build/shot.png") |
| 592 | sim_rotate | Rotate simulator device orientation | sim_rotate("landscape") |
| 593 | sim_inject_touch | Inject synthetic touch event at (x, y) | sim_inject_touch(120.0, 240.0) |
| 594 | plugin_load | Load IDE/compiler plugin module | let p = plugin_load("linter_strict") |
| 595 | plugin_unload | Unload plugin module | plugin_unload(p) |
| 596 | gen_openapi | Generate OpenAPI spec from routes | let spec = gen_openapi(router) |
| 597 | gen_orm_sql | Generate DDL SQL from model | let sql = gen_orm_sql(BatchRecord) |
| 598 | checksum_sha256_file | Compute SHA-256 checksum of file | let h = checksum_sha256_file("app.apk") |
| 599 | release_manifest | Generate release manifest metadata | let m = release_manifest("0.1.0") |
| 600 | sdk_info | Query installed Lumex SDK info | let info = sdk_info() |
