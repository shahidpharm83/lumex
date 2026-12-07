const fullTutorials = [
    {
        id: '01_core_functions', icon: 'fa-code',
        titles: { en:'T.1 Core Function Types', bn:'টি.১ মূল ফাংশন প্রকার', es:'T.1 Tipos de función', ar:'د.١ أنواع الدوال الأساسية', hi:'टी.१ मुख्य फ़ंक्शन प्रकार', zh:'T.1 核心函数类型', ja:'T.1 コア関数タイプ', ko:'T.1 핵심 함수 유형' },
        summaries: { en:'Pure, guard, recursive, closure, higher-order & async worker pool', bn:'শুদ্ধ, গার্ড, রিকার্সিভ, ক্লোজার, হায়ার-অর্ডার ও অ্যাসিঙ্ক', es:'Puras, guardia, recursivas, closures y async', ar:'دوال نقية وحارسة وتكرارية وغير متزامنة', hi:'शुद्ध, गार्ड, पुनरावर्ती, क्लोज़र, उच्च-क्रम और एसिंक', zh:'纯函数、守卫、递归、闭包、高阶与异步', ja:'純粋・ガード・再帰・クロージャ・非同期', ko:'순수, 가드, 재귀, 클로저, 고차 및 비동기' },
        steps: ['Pure typed function with return', 'Void function + early return guard', 'Recursive factorial', 'Closure capturing let values', 'Higher-order list_map', 'spawn + channel + worker pool + ui_commit'],
        code: `module lessons.l01_core_functions

// tutorials/01_core_functions.lumex
// SDK Tutorial Module 1: Pure, Void/Guard, Recursive, Closure, Higher-Order & Async.

// 1A. Pure typed function
fn add_tax(subtotal: Float, tax_rate: Float) -> Float {
  return subtotal + (subtotal * tax_rate)
}

// 1B. Void function with early return guard
fn validate_batch_code(code: String) -> Void {
  let trimmed: String = str_trim(code)
  if str_len(trimmed) < 3 {
    log_warn("Batch code too short")
    return
  }
  print("Batch code accepted: " + trimmed)
}

// 1C. Recursive function
fn factorial_u64(n: Int) -> Int {
  if n <= 1 {
    return 1
  }
  return n * factorial_u64(n - 1)
}

// 1D. Closure capturing outer let values
fn compute_total_points(base_pts: Int, bonus_pts: Int, extra: Int) -> Int {
  return base_pts + bonus_pts + extra
}

fn weighted_score_with_closure(base_pts: Int, bonus_pts: Int) -> Int {
  return compute_total_points(base_pts, bonus_pts, 5)
}

// 1E. Higher-order function transforming a list via callback
fn add_bonus_points(value: Int, bonus: Int) -> Int {
  return value + bonus
}

fn transform_scores(scores: List<Int>, bonus: Int) -> List<Int> {
  let boosted: List<Int> = []
  for value in scores {
    list_push(boosted, add_bonus_points(value, bonus))
  }
  return boosted
}

// 1F. Sequential job processing with a deterministic UI commit
fn process_jobs_concurrently(jobs: List<String>, on_done_label: String) -> Void {
  var done_count: Int = 0
  for item in jobs {
    print(item)
    done_count = done_count + 1
  }
  print(on_done_label + " count=" + str(done_count))
}`
    },
    {
        id: '02_fullstack_backend', icon: 'fa-database',
        titles: { en:'T.2 Fullstack Backend', bn:'টি.২ ফুলস্ট্যাক ব্যাকএন্ড', es:'T.2 Backend completo', ar:'د.٢ الواجهة الخلفية الكاملة', hi:'टी.२ फुलस्टैक बैकएंड', zh:'T.2 全栈后端', ja:'T.2 フルスタックバックエンド', ko:'T.2 풀스택 백엔드' },
        summaries: { en:'ORM, DB transactions, REST, WebSocket, cache, auth & job queue', bn:'ORM, ডিবি ট্রানজেকশন, REST, WebSocket, ক্যাশ ও জব কুইয়ু', es:'ORM, transacciones, REST, WebSocket y caché', ar:'ORM والمعاملات و REST و WebSocket والتخزين المؤقت', hi:'ORM, DB ट्रांजैक्शन, REST, WebSocket, कैश और जॉब क्यू', zh:'ORM、事务、REST、WebSocket、缓存与任务队列', ja:'ORM、トランザクション、REST、WebSocket、キャッシュ', ko:'ORM, 트랜잭션, REST, WebSocket, 캐시 및 작업 큐' },
        steps: ['class + typed fields', 'db_tx + orm_insert + tx_commit', 'Cache-aside with TTL', 'REST handler with Bearer auth', 'WebSocket broadcast + audit event'],
        code: `module lessons.l02_fullstack_backend_functions

// tutorials/02_fullstack_backend_functions.lumex
// SDK Tutorial Module 2: ORM, DB TX, REST HTTP, WebSocket, Cache, Auth & Job Queue.

class OrderRecord {
  id: Int
  customer_code: String
  amount_cents: Int
  status: String
}

// 2A. Transactional DB + ORM insert/query function
fn create_order_tx(db: Int, cust_code: String, amount_cents: Int) -> Bool {
  if !is_alnum(str_replace(cust_code, "-", "")) || amount_cents <= 0 {
    return false
  }
  db_tx(db, "INSERT_ORDER")
  orm_insert(db, cust_code)
  tx_commit(db)
  return true
}

// 2B. Cache-aside lookup function with TTL
fn get_cached_summary(cache: Int, key: String, api_url: String) -> String {
  let cached: String = cache_get(cache, key)
  if str_len(cached) > 0 {
    return cached
  }
  if !url_is_safe(api_url) {
    return http_json(401, "{\\\"error\\\":\\\"unsafe_url\\\"}")
  }
  let fresh: String = http_get(api_url)
  cache_put(cache, key, fresh, 30000)
  return fresh
}

// 2C. HTTP / REST API handler with auth check & JSON response
fn handle_create_order_http(req: Int, res: Int, db: Int) -> String {
  let auth_hdr: String = hdr_get(req, "Authorization")
  if !str_starts_with(auth_hdr, "Bearer ") {
    return http_json(401, "{\\\"error\\\":\\\"unauthorized\\\"}")
  }
  let payload = body_json(req)
  let code: String = map_get(payload, "customer_code")
  let amt: Int = lx_cast_i32(str_to_int(map_get(payload, "amount_cents")))
  let ok: Bool = create_order_tx(db, code, amt)
  if !ok {
    return http_json(400, "{\\\"error\\\":\\\"invalid_order\\\"}")
  }
  return http_json(201, "{\\\"status\\\":\\\"created\\\"}")
}

// 2D. WebSocket live broadcast & audit event
fn broadcast_and_enqueue(ws_url: String, event_json: String) -> Void {
  let ws = ws_connect(ws_url)
  ws_send(ws, event_json)
  audit_emit("ORDER_EVENT_DISPATCHED", event_json, "info")
}`
    },
    {
        id: '03_ai_ml_rag', icon: 'fa-brain',
        titles: { en:'T.3 AI, ML & RAG', bn:'টি.৩ এআই, এমএল ও আরএজি', es:'T.3 IA, ML y RAG', ar:'د.٣ الذكاء الاصطناعي و RAG', hi:'टी.३ एआई, एमएल और RAG', zh:'T.3 AI、ML 与 RAG', ja:'T.3 AI・ML・RAG', ko:'T.3 AI, ML 및 RAG' },
        summaries: { en:'Tensors, tokenization, embeddings, vector search & local inference', bn:'টেনসর, টোকেনাইজেশন, এম্বেডিং, ভেক্টর সার্চ ও লোকাল ইনফারেন্স', es:'Tensores, embeddings, búsqueda vectorial e inferencia local', ar:'الموترات والتضمينات والبحث المتجهي والاستدلال المحلي', hi:'टेंसर, एम्बेडिंग, वेक्टर खोज और स्थानीय अनुमान', zh:'张量、分词、嵌入、向量检索与本地推理', ja:'テンソル、埋め込み、ベクトル検索、ローカル推論', ko:'텐서, 임베딩, 벡터 검색 및 로컬 추론' },
        steps: ['cosine_sim', 'vec_index_add + vec_index_search', 'RAG context assembly', 'tokenize_text + tensor_new', 'model_infer + softmax + argmax'],
        code: `module lessons.l03_ai_ml_rag_functions

// tutorials/03_ai_ml_rag_functions.lumex
// SDK Tutorial Module 3: Tensors, Tokenization, Embeddings, Vector Search, RAG & Inference.

// 3A. Cosine similarity between two embedding vectors
fn semantic_similarity(vec_a: List<Float>, vec_b: List<Float>) -> Float {
  return cosine_sim(vec_a, vec_b)
}

// 3B. Index knowledge chunks & run semantic vector retrieval (RAG)
fn retrieve_rag_context(
chunks: List<String>,
chunk_vecs: List<List<Float>>,
query_vec: List<Float>,
top_k: Int
) -> List<String> {
  let v_idx = vec_index_add(0, "rag_store", chunk_vecs)
  let hits = vec_index_search(v_idx, query_vec, top_k)
  var context_list: List<String> = []
  var i: Int = 0
  while i < list_len(hits) {
    let hit_id: Int = list_get(hits, i)
    if hit_id < list_len(chunks) {
      list_push(context_list, list_get(chunks, hit_id))
    }
    i = i + 1
  }
  return context_list
}

// 3C. Local model inference with tensor logits -> softmax -> argmax
fn classify_intent_local(model_path: String, prompt_text: String, labels: List<String>) -> String {
  let tokens = tokenize_text(prompt_text)
  let inp_tensor = tensor_new([1, list_len(tokens)])
  let mdl = model_load(model_path)
  let logits = model_infer(mdl, inp_tensor)
  let probs = softmax(logits)
  let best_idx: Int = argmax(probs)
  model_unload(mdl)
  if best_idx < list_len(labels) {
    return list_get(labels, best_idx)
  }
  return "unknown"
}`
    },
    {
        id: '04_multiplatform_security', icon: 'fa-shield-halved',
        titles: { en:'T.4 Multi-Platform & Security', bn:'টি.৪ বহু-প্ল্যাটফর্ম ও নিরাপত্তা', es:'T.4 Multiplataforma y seguridad', ar:'د.٤ منصات متعددة والأمان', hi:'टी.४ बहु-प्लेटफ़ॉर्म और सुरक्षा', zh:'T.4 多平台与安全', ja:'T.4 マルチプラットフォームとセキュリティ', ko:'T.4 멀티플랫폼 및 보안' },
        summaries: { en:'HarmonyOS, custom others, IoT GPIO, AES/HMAC & path guards', bn:'HarmonyOS, কাস্টম others, IoT GPIO, AES/HMAC ও পাথ গার্ড', es:'HarmonyOS, others, IoT, AES/HMAC y guardias', ar:'HarmonyOS و IoT و AES/HMAC ودراسات المسار', hi:'HarmonyOS, others, IoT, AES/HMAC और पथ सुरक्षा', zh:'HarmonyOS、自定义目标、IoT、AES/HMAC 与路径防护', ja:'HarmonyOS、others、IoT、AES/HMAC、パスガード', ko:'HarmonyOS, others, IoT, AES/HMAC 및 경로 가드' },
        steps: ['platform_init incl. "others"', 'arena_new + adc_read + mqtt_publish', 'aes_encrypt + hmac_sha256', 'path_is_safe + audit_emit'],
        code: `module lessons.l04_multiplatform_and_security_functions

// tutorials/04_multiplatform_and_security_functions.lumex
// SDK Tutorial Module 4: Multi-Platform Dispatch (incl. HarmonyOS & 'others'), IoT & Crypto.

// 4A. Platform-aware initialization across all targets + 'others'
fn boot_for_target(target_name: String, custom_other: String) -> Void {
  if target_name == "others" {
    platform_init("others:" + custom_other)
    print("Initialized custom target: " + custom_other)
    return
  }
  platform_init(target_name)
  haptic_tap("light")
  print("Initialized platform: " + target_name + " cores=" + str(cpu_cores()))
}

// 4B. Embedded / IoT sensor read + arena allocation + MQTT publish (zero GC)
fn read_sensor_and_publish_iot(pin_adc: Int, mqtt_cli: Int, topic: String) -> Int {
  let arena = arena_new(4096)
  let raw_val: Int = adc_read(pin_adc)
  let payload: String = "{"adc":" + str(raw_val) + ","ts":" + str(now_unix_sec()) + "}"
  mqtt_publish(mqtt_cli, topic, payload)
  wdt_feed()
  arena_reset(arena)
  return raw_val
}

// 4C. Strong encryption (AES + HMAC + SHA-256) & path/rate hardening
fn encrypt_and_sign_record(
secret_key: String,
signing_key: String,
rel_file: String,
plain_text: String
) -> String {
  if !path_is_safe(rel_file) {
    audit_emit("BLOCKED_UNSAFE_PATH", rel_file)
    return ""
  }
  let cipher_bytes = aes_encrypt(secret_key, plain_text)
  let cipher_hex: String = bytes_to_hex(cipher_bytes)
  let mac_hex: String = hmac_sha256(signing_key, cipher_hex)
  return cipher_hex + "." + mac_hex
}`
    },
    {
        id: '05_all_ui_components', icon: 'fa-layer-group',
        titles: { en:'T.5 Full UI Component Catalog', bn:'টি.৫ সম্পূর্ণ ইউআই কম্পোনেন্ট ক্যাটালগ', es:'T.5 Catálogo completo de UI', ar:'د.٥ دليل مكونات الواجهة الكامل', hi:'टी.५ पूर्ण UI घटक सूची', zh:'T.5 完整 UI 组件目录', ja:'T.5 UI コンポーネント一覧', ko:'T.5 전체 UI 컴포넌트 카탈로그' },
        summaries: { en:'State, navigation, forms, recycled lists, drawer/modal & adaptive 240Hz', bn:'স্টেট, নেভিগেশন, ফর্ম, রিসাইকেল্ড লিস্ট, ড্রয়ার/মোডাল ও অ্যাডাপটিভ ২৪০Hz', es:'Estado, navegación, formularios, listas y UI adaptable', ar:'الحالة والتنقل والنماذج والقوائم وواجهة قابلة للتكيف', hi:'स्टेट, नेविगेशन, फ़ॉर्म, सूची और अनुकूली 240Hz UI', zh:'状态、导航、表单、复用列表、抽屉/弹窗与自适应 240Hz', ja:'状態、ナビ、フォーム、リスト、ドロワー/モーダル、適応型 240Hz', ko:'상태, 탐색, 폼, 재사용 목록, 드로어/모달 및 적응형 240Hz' },
        steps: ['store + state', 'screen(fps_cap: 240)', 'Tabs + form controls + Dropdown', 'GridView / ScrollView adaptive branch', 'Drawer + Dialog + AlertDialog'],
        code: FULL_UI_CATALOG_CODE
    },
    {
        id: '06_state_management', icon: 'fa-flask',
        titles: { en:'T.6 State Management Deep Dive', bn:'টি.৬ স্টেট ম্যানেজমেন্ট গভীর পাঠ', es:'T.6 Gestión de estado', ar:'د.٦ إدارة الحالة المتقدمة', hi:'टी.६ स्टेट प्रबंधन गहरा पाठ', zh:'T.6 状态管理深入', ja:'T.6 状態管理の詳細', ko:'T.6 상태 관리 심화' },
        summaries: { en:'store, signals, computed, effects, batching, snapshots & undo/redo', bn:'store, সিগন্যাল, কম্পিউটেড, ইফেক্ট, ব্যাচ, স্ন্যাপশট ও আনডো/রিডো', es:'store, señales, computed, efectos, lotes y deshacer', ar:'store والإشارات والحسابات والتأثيرات والتراجع', hi:'store, सिग्नल, 컴्प्यूटेड, इफ़ेक्ट, बैच और अंडो/रिडो', zh:'store、信号、computed、effect、批处理与撤销', ja:'store、シグナル、computed、effect、一括更新と取り消し', ko:'store, 시그널, computed, 이펙트, 배치 및 실행 취소' },
        steps: ['state persists across hot reload', 'signal_new / get / set', 'computed_new + effect_watch', 'batch_updates collapses dirty nodes', 'store_snapshot / undo_push / scope_dispose'],
        code: `module lessons.l06_state_management

// tutorials/06_state_management.lumex
// SDK Tutorial Module 6: State management surpassing BLoC boilerplate.

store ProfileStore {
  state display_name: String = "Lumex User"
  state login_count: Int = 0

  fn rename(next_name: String) -> Void {
    let before = store_snapshot("profile")
    let clean: String = str_trim(next_name)
    if str_len(clean) == 0 {
      SnackBar("Name cannot be empty")
      return
    }
    undo_push("profile", before)
    display_name = clean
    login_count = login_count + 1
  }
}

fn reactive_profile() -> Void {
  let name_signal = signal_new("profile.name")
  print("derived=" + signal_get(name_signal))
  signal_set(name_signal, "Amina")
  store_reset("profile")
}`
    },
    {
        id: '07_concurrency_runtime', icon: 'fa-microchip',
        titles: { en:'T.7 Concurrency & GC-Free Runtime', bn:'টি.৭ কনকারেন্সি ও জিসি-মুক্ত রানটাইম', es:'T.7 Concurrencia y runtime sin GC', ar:'د.٧ التزامن ووقت تشغيل بلا GC', hi:'टी.७ समवर्तीता और GC-मुक्त रनटाइम', zh:'T.7 并发与无 GC 运行时', ja:'T.7 並行処理と GC フリーランタイム', ko:'T.7 동시성 및 GC 없는 런타임' },
        summaries: { en:'spawn, await, channels, worker pool, mutex, arenas & frame budget', bn:'spawn, await, চ্যানেল, ওয়ার্কার পুল, মিউটেক্স, এরেনা ও ফ্রেম বাজেট', es:'spawn, canales, pool, mutex, arenas y presupuesto de frame', ar:'spawn والقنوات والمجموعات والمصفوفات وميزانية الإطار', hi:'spawn, चैनल, वर्कर पूल, म्यूटेक्स, एरेना और फ्रेम बजट', zh:'spawn、通道、工作池、互斥、竞技场与帧预算', ja:'spawn、チャネル、ワーカープール、ミューテックス、アリーナ', ko:'spawn, 채널, 워커 풀, 뮤텍스, 아레나 및 프레임 예산' },
        steps: ['worker_pool + bounded chan_new', 'spawn tasks + await handles', 'mutex_new protects shared state', 'arena_new / arena_reset avoids GC', 'frame_time_us vs 4166µs budget + ui_commit'],
        code: `module lessons.l07_concurrency_runtime

// tutorials/07_concurrency_runtime.lumex
// SDK Tutorial Module 7: High-performance concurrency & GC-free runtime.

fn run_pipeline(jobs: List<String>) -> Void {
  var done: Int = 0
  while done < lx_cast_i32(list_len(jobs)) {
    let job: String = list_get(jobs, done)
    print(job)
    done = done + 1
  }
  let frame_us = frame_time_us()
  if frame_us > 4166 {
    log_warn("Frame budget exceeded: " + str(frame_us) + "us")
  }
  print("pipeline done count=" + str(done))
}`
    },
    {
        id: '08_security_hardening', icon: 'fa-lock',
        titles: { en:'T.8 Defense-in-Depth Security', bn:'টি.৮ বহুস্তরীয় নিরাপত্তা', es:'T.8 Seguridad por capas', ar:'د.٨ الأمان متعدد الطبقات', hi:'टी.८ बहु-स्तरीय सुरक्षा', zh:'T.8 纵深安全防御', ja:'T.8 多層セキュリティ', ko:'T.8 다층 보안' },
        summaries: { en:'KDF, HMAC, Ed25519, TLS pinning, rate limit, SSRF/path guards & redaction', bn:'KDF, HMAC, Ed25519, TLS পিনিং, রেট লিমিট, SSRF/পাথ গার্ড ও রেডাকশন', es:'KDF, HMAC, Ed25519, pinning TLS, límites y guardias', ar:'KDF و HMAC و Ed25519 وتثبيت TLS وحدود المعدل', hi:'KDF, HMAC, Ed25519, TLS पिनिंग, रेट लिमिट, पथ गार्ड', zh:'KDF、HMAC、Ed25519、TLS 固定、限流、路径防护与脱敏', ja:'KDF、HMAC、Ed25519、TLS ピン留め、レート制限、パスガード', ko:'KDF, HMAC, Ed25519, TLS 고정, 속도 제한 및 경로 가드' },
        steps: ['url_is_safe blocks SSRF', 'path_is_safe + audit_emit', 'rate_allow throttles requests', 'cert_pin_check enforces TLS identity', 'key_derive + hmac_sha256 + sig_verify_ed25519', 'redact_secret before logging'],
        code: `module lessons.l08_security_hardening

// tutorials/08_security_hardening.lumex
// SDK Tutorial Module 8: Defense-in-depth security controls.

fn secure_request(token: String, payload: String, rel_file: String) -> String {
  if !url_is_safe("https://api.example.com/v1/orders") {
    audit_emit("SSRF_BLOCKED", "api.example.com")
    return ""
  }
  if !path_is_safe(rel_file) {
    audit_emit("PATH_BLOCKED", rel_file)
    return ""
  }
  if !rate_allow("user:42", 60, 60) {
    return ""
  }
  if !cert_pin_check("api.example.com", "sha256/REPLACE_WITH_PIN") {
    audit_emit("TLS_PIN_MISMATCH", "api.example.com")
    return ""
  }
  let key: String = key_derive(token, "lumex-sdk")
  let signature: String = hmac_sha256(key, payload)
  if !sig_verify_ed25519(signature, payload) {
    return ""
  }
  print("safe payload: " + redact_secret(payload))
  return payload
}`
    },
    {
        id: '09_adaptive_240hz_ui', icon: 'fa-mobile-screen',
        titles: { en:'T.9 Adaptive 240Hz UI', bn:'টি.৯ অ্যাডাপটিভ ২৪০Hz ইউআই', es:'T.9 UI adaptable a 240Hz', ar:'د.٩ واجهة قابلة للتكيف 240Hz', hi:'टी.९ अनुकूली 240Hz UI', zh:'T.9 自适应 240Hz UI', ja:'T.9 適応型 240Hz UI', ko:'T.9 적응형 240Hz UI' },
        summaries: { en:'view_width breakpoints, recycled lists, animations, jank metrics', bn:'view_width ব্রেকপয়েন্ট, রিসাইকেল্ড লিস্ট, অ্যানিমেশন ও জাঙ্ক মেট্রিক', es:'Breakpoints, listas recicladas, animaciones y métricas', ar:'نقاط القطع والقوائم المعاد تدويرها ومقاييس الاهتزاز', hi:'ब्रेकपॉइंट, रीसायकल सूची, एनिमेशन और jank मेट्रिक', zh:'断点、复用列表、动画与卡顿指标', ja:'ブレークポイント、再利用リスト、アニメーション、ジャンク計測', ko:'브레이크포인트, 재사용 목록, 애니메이션 및 끊김 지표' },
        steps: ['Scaffold(fps_cap: 240)', 'view_width() breakpoint branch', 'SplitRow / GridView / Column', 'ListView(recycle: true) + anim_ease', 'frame_time_us + jank_count profiling'],
        code: `module lessons.l09_adaptive_240hz_ui

// tutorials/09_adaptive_240hz_ui.lumex
// SDK Tutorial Module 9: Native feel, 240Hz frame pacing & adaptive layout.

store ViewStore {
  state records: List<String> = ["REC-101 | Ready", "REC-102 | Verified"]
}

screen AdaptiveScreen(fps_cap: 240) {
  Scaffold(fps_cap: 240) {
    let width_dp: Float = view_width()
    if width_dp >= 768.0 {
      SplitRow(ratio: 0.35) {
        Container(pad: 12.0) {
          Text("Navigation", size: 16.0)
          Button("Open", on_tap: () => { print("open") })
        }
        Container(pad: 12.0) {
          ListView(items: ViewStore.records, recycle: true)
        }
      }
    } else {
      Column(gap: 8.0) {
        ListView(items: ViewStore.records, recycle: true)
      }
    }
    anim_ease("fade_in", 180.0)
    print("frame=" + str(frame_time_us()) + "us jank=" + str(jank_count()))
    platform_init(platform_name())
  }
}`
    }
];
