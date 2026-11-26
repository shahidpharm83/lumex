use axum::{
    routing::{get, post},
    extract::Json,
    Router, response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

mod compiler;

#[derive(Serialize, Deserialize)]
struct CompileRequest {
    code: String,
    target: String,
    #[serde(default)]
    modules: HashMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct CompileResponse {
    success: bool,
    ast_nodes: usize,
    output_binary_size_bytes: usize,
    diagnostics: Vec<String>,
    generated_ir: String,
    execution_output: String,
    native_codegen_status: String,
    native_target_triple: Option<String>,
    native_artifact_format: Option<String>,
    native_artifact_base64: Option<String>,
    native_diagnostics: Vec<String>,
    native_ui_theme: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
struct AgentQuery {
    prompt: String,
    language: String,
}

#[derive(Serialize, Deserialize)]
struct AgentResponse {
    reply: String,
    suggested_code: String,
    symbols_used: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/compile", post(compile_handler))
        .route("/api/fmt", post(fmt_handler))
        .route("/api/agent", post(agent_handler))
        .route("/api/symbols", get(symbols_handler))
        .layer(CorsLayer::permissive());

    let port = match std::env::var("LUMEX_PORT") {
        Ok(value) => value.parse::<u16>()?,
        Err(std::env::VarError::NotPresent) => 8081,
        Err(error) => {
            return Err(Box::new(error) as Box<dyn std::error::Error>);
        }
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    tracing::info!("Lumex Rust SDK listening at http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "engine": "Lumex Rust SDK v0.1.0",
        "frame_budget_us": 4166,
        "language_profile": "core interpreter with partial LLVM object codegen; v11 syntax compatibility (module/import/let/state/fn/return/struct/store/screen/ui)",
        "supported_symbols": 1200
    }))
}

fn native_ui_theme_for_target(target: &str, code: &str) -> serde_json::Value {
    let (platform, family, layout, density, navigation, engine, accent, surface, background, text, muted, border, radius, font) = match target {
        "Android" => ("android", "material3", "stack", "mobile", "three-button-nav", "Material 3 / Android", "#a5b4fc", "#0f172a", "#020617", "#e2e8f0", "#94a3b8", "#334155", "14px", "Roboto, system-ui, sans-serif"),
        "iOS" => ("ios", "cupertino", "stack", "mobile", "home-indicator", "UIKit / iOS", "#38bdf8", "#111827", "#020617", "#f8fafc", "#a5b4ff", "#334155", "20px", "SF Pro Text, -apple-system, BlinkMacSystemFont, sans-serif"),
        "HarmonyOS" => ("harmonyos", "arkui", "stack", "mobile", "gesture-nav", "ArkUI / HarmonyOS", "#22d3ee", "#0e2933", "#021018", "#e0f2fe", "#7dd3fc", "#155e75", "18px", "HarmonyOS Sans, system-ui, sans-serif"),
        "Windows" => ("windows", "fluent", "split-pane", "desktop", "window-controls", "WinUI / Windows", "#60a5fa", "#111827", "#020617", "#f8fafc", "#9ca3af", "#374151", "4px", "Segoe UI Variable, Segoe UI, system-ui, sans-serif"),
        "macOS" => ("macos", "appkit", "split-pane", "desktop", "traffic-lights", "AppKit / macOS", "#c084fc", "#18181b", "#09090b", "#f4f4f5", "#a1a1aa", "#3f3f46", "10px", "SF Pro Text, -apple-system, BlinkMacSystemFont, sans-serif"),
        "Linux" => ("linux", "gtk", "split-pane", "desktop", "window-controls", "GTK / Linux", "#fbbf24", "#18181b", "#09090b", "#fafafa", "#a1a1aa", "#3f3f46", "8px", "Inter, system-ui, sans-serif"),
        "Web (WASM)" => ("web", "chromium", "browser", "web", "browser-chrome", "Chromium / Web", "#f97316", "#111827", "#020617", "#f8fafc", "#9ca3af", "#374151", "10px", "Inter, system-ui, sans-serif"),
        "Embedded/IoT" => ("embedded", "embedded", "terminal", "embedded", "hardware-buttons", "Zero-GC / Embedded", "#4ade80", "#052e16", "#020617", "#dcfce7", "#86efac", "#14532d", "2px", "ui-monospace, SFMono-Regular, Consolas, monospace"),
        _ => ("custom", "lumex", "stack", "mobile", "gesture-nav", "Lumex Native Runtime", "#818cf8", "#0f172a", "#020617", "#e2e8f0", "#94a3b8", "#334155", "12px", "Inter, system-ui, sans-serif")
    };
    serde_json::json!({
        "version": "lumex-ui-theme/1",
        "source": "lumex-rust-sdk",
        "target": target,
        "platform": platform,
        "family": family,
        "layout": layout,
        "density": density,
        "navigation": navigation,
        "engine": engine,
        "tokens": {
            "accent": accent,
            "surface": surface,
            "background": background,
            "text": text,
            "muted": muted,
            "border": border,
            "radius": radius,
            "font": font
        },
        "capabilities": {
            "status_bar": !matches!(target, "Embedded/IoT"),
            "window_controls": matches!(target, "Windows" | "macOS" | "Linux" | "Web (WASM)"),
            "touch": matches!(target, "Android" | "iOS" | "HarmonyOS"),
            "pointer": matches!(target, "Windows" | "macOS" | "Linux" | "Web (WASM)")
        },
        "declarations": {
            "ui_screens": code.matches("lx_ui_screen").count(),
            "stores": code.matches("lx_store").count()
        }
    })
}

async fn compile_handler(Json(payload): Json<CompileRequest>) -> impl IntoResponse {
    let result = compiler::compile_project(&payload.code, &payload.modules, &payload.target);
    Json(CompileResponse {
        success: result.success,
        ast_nodes: result.ast_nodes,
        output_binary_size_bytes: result.output_binary_size_bytes,
        diagnostics: result.diagnostics,
        generated_ir: result.generated_ir,
        execution_output: result.execution_output,
        native_codegen_status: result.native_codegen_status,
        native_target_triple: result.native_target_triple,
        native_artifact_format: result.native_artifact_format,
        native_artifact_base64: result.native_artifact_base64,
        native_diagnostics: result.native_diagnostics,
        native_ui_theme: native_ui_theme_for_target(&payload.target, &payload.code),
    })
}

async fn agent_handler(Json(payload): Json<AgentQuery>) -> impl IntoResponse {
    let prompt = payload.prompt.to_lowercase();
    let lang = payload.language;

    let (reply, code, symbols) = if prompt.contains("ui") || prompt.contains("screen") || prompt.contains("component") {
        (
            match lang.as_str() {
                "bn" => "এখানে একটি সম্পূর্ণ ২৪০Hz রেসপন্সিভ ইউআই স্ক্রিন এবং রিয়্যাক্টিভ স্টোর কোড দেওয়া হলো:",
                _ => "Here is a complete 240Hz responsive UI screen and reactive store example in Lumex (.lumex):"
            },
            r#"pubx lx_store AppStore {
    lx_keep_state mutv title: lx_str = "Lumex Enterprise App"
    lx_keep_state mutv counter: lx_u32 = 0

    pubx fnx increment() : void {
        counter = counter + 1
        lx_mark_dirty("counter_label")
    }
}

pubx lx_ui_screen DashboardScreen(fps_cap: 240) {
    lx_view_root(fps_cap: 240) {
        lx_panel(pad: 16.0) {
            lx_stack_col(gap: 12.0) {
                lx_stack_row(gap: 10.0) {
                    lx_label(AppStore.title, size: 20.0)
                    lx_badge("240Hz VSync")
                }
                lx_divider(thickness: 1.0)
                lx_card(pad: 14.0) {
                    lx_stack_col(gap: 10.0) {
                        lx_label("Count: " + lx_str(AppStore.counter), size: 16.0)
                        lx_btn("Increment Counter", on_tap: () => {
                            AppStore.increment()
                        })
                    }
                }
            }
        }
    }
}"#.to_string(),
            vec!["lx_store".to_string(), "lx_ui_screen".to_string(), "lx_view_root".to_string(), "lx_panel".to_string(), "lx_stack_col".to_string(), "lx_btn".to_string(), "lx_mark_dirty".to_string()]
        )
    } else if prompt.contains("rag") || prompt.contains("ai") || prompt.contains("vector") {
        (
            match lang.as_str() {
                "bn" => "এখানে লোকাল এআই, ভেক্টর সার্চ এবং RAG কুয়েরি করার Lumex কোড দেওয়া হলো:",
                _ => "Here is a built-in AI, embedding vector search, and RAG retrieval function in Lumex (.lumex):"
            },
            r#"pubx fnx retrieve_rag_context(
    chunks: lx_list<lx_str>,
    chunk_vecs: lx_list<lx_list<lx_f32>>,
    query_vec: lx_list<lx_f32>,
    top_k: lx_u32
) : lx_list<lx_str> {
    fixv v_idx = lx_vec_index_add(0, "rag_store", chunk_vecs)
    fixv hits = lx_vec_index_search(v_idx, query_vec, top_k)
    mutv context_list: lx_list<lx_str> = []
    mutv i: lx_u32 = 0
    while i < lx_list_len(hits) {
        fixv hit_id: lx_u32 = lx_list_get(hits, i)
        if hit_id < lx_list_len(chunks) {
            lx_list_push(context_list, lx_list_get(chunks, hit_id))
        }
        i = i + 1
    }
    giv context_list
}"#.to_string(),
            vec!["lx_vec_index_add".to_string(), "lx_vec_index_search".to_string(), "lx_list_push".to_string(), "lx_cosine_sim".to_string()]
        )
    } else {
        (
            match lang.as_str() {
                "bn" => "আপনার রিকোয়েস্ট অনুযায়ী স্ট্যান্ডার্ড Lumex ব্যাকএন্ড ও ট্রানজেকশন ফাংশন প্রস্তুত:",
                _ => "Here is your requested Lumex backend ORM and transaction function (.lumex):",
            },
            r#"pubx lx_model ItemRecord {
    id: lx_u64 @pk @auto
    name: lx_str @index
    qty: lx_i32
}

pubx fnx create_item_tx(db: lx_i64, name: string, qty: lx_i32) : lx_bitflag {
    if lx_str_len(name) == 0 || qty < 0 {
        giv false
    }
    lx_db_tx(db, (tx) => {
        fixv rec = ItemRecord { id: 0, name: name, qty: qty }
        lx_orm_insert(tx, rec)
        lx_tx_commit(tx)
    })
    giv true
}"#
            .to_string(),
            vec![
                "lx_db_tx".to_string(),
                "lx_orm_insert".to_string(),
                "lx_tx_commit".to_string(),
                "lx_str_len".to_string(),
            ],
        )
    };

    Json(AgentResponse {
        reply: reply.to_string(),
        suggested_code: code,
        symbols_used: symbols,
    })
}

async fn symbols_handler() -> impl IntoResponse {
    Json(vec![
        serde_json::json!({ "domain": 1, "category": "Core Strings, Math, Algebra, Scientific & Collections", "range": "1–75", "sample_symbols": "str_len, str_trim, str_split, math_abs, math_sqrt, math_sin, math_cos, math_gcd, list_new, map_new, set_new" }),
        serde_json::json!({ "domain": 2, "category": "Memory Arenas, Zero-GC Lifetimes, Concurrency & Channels", "range": "76–135", "sample_symbols": "arena_new, arena_alloc, arena_reset, spawn, await, chan_new, chan_send, chan_recv, mutex_new, atomic_i64_new" }),
        serde_json::json!({ "domain": 3, "category": "Reactive State Stores, Signals, Offline Sync & Undo/Redo", "range": "136–185", "sample_symbols": "signal_new, signal_get, signal_set, computed_new, store_get, history_undo, sync_queue_push, ui_commit" }),
        serde_json::json!({ "domain": 4, "category": "Cross-Platform 240Hz UI, Platform Theming, Safe Areas & Gestures", "range": "186–285", "sample_symbols": "run_app, view_root, col, row, grid, text, btn, input, platform_name, safe_area_top, anim_spring, haptic_tap" }),
        serde_json::json!({ "domain": 5, "category": "Fullstack HTTP, WebSockets, Database, ORM, Cache & Background Jobs", "range": "286–385", "sample_symbols": "http_server, router_new, route_get, ws_upgrade, db_connect, db_tx, orm_insert, cache_new, job_q_new" }),
        serde_json::json!({ "domain": 6, "category": "AI, Tensors, Embeddings, Vector Search, RAG & Voice Coding Agent", "range": "386–455", "sample_symbols": "tensor_zeros, tensor_matmul, vec_cosine_sim, vec_index_search, embed_text, rag_query, speech_to_text" }),
        serde_json::json!({ "domain": 7, "category": "Security, Cryptography, Auth, RBAC & Input/URL Guards", "range": "456–515", "sample_symbols": "sha256, blake3, hmac_sha256, uuid_v4, password_hash, aes_gcm_encrypt, jwt_sign, role_has, url_is_safe" }),
        serde_json::json!({ "domain": 8, "category": "Embedded/IoT Hardware, Compiler/LSP Diagnostics, Profiling & Packaging", "range": "516–600", "sample_symbols": "gpio_mode, gpio_write, gpio_read, adc_read_mv, i2c_open, spi_open, ast_format, pkg_apk, pkg_win_exe, pkg_web_bundle" }),
        serde_json::json!({ "domain": 9, "category": "Extended Flutter-Parity UI Widgets & AGI-First Adaptive UI", "range": "601–720", "sample_symbols": "scaffold, safe_area, sliver_scroll_view, nav_rail, data_table, hero_box, agi_ui_morph, agi_intent_layout, agi_fold_hinge" }),
        serde_json::json!({ "domain": 10, "category": "Advanced Math, Calculus, Linear Algebra, Statistics, Physics & Chemistry", "range": "721–860", "sample_symbols": "calc_derivative, calc_integral, alg_mat_det, stat_mean, stat_std_dev, phys_const, phys_kinematics, phys_ohms_law, chem_molar_mass, chem_ph_strong" }),
        serde_json::json!({ "domain": 11, "category": "Static Servers, Microservices, Service Mesh & Database Engine Design", "range": "861–970", "sample_symbols": "static_server_new, circuit_breaker_new, db_engine_open, wal_open, wal_append, btree_new, btree_insert, btree_get, bloom_filter_new, shard_locate" }),
        serde_json::json!({ "domain": 12, "category": "2D/3D Game Engine, ECS, Physics World, Shaders, Quantum QPU & OS Kernel", "range": "971–1200", "sample_symbols": "ecs_world_new, ecs_spawn, phys2d_world_new, os_boot_info, os_phys_alloc_frame, os_vmm_map, os_proc_create, os_ipc_port_new, lx_qubit_alloc, lx_gate_hadamard, lx_statevector, bloch_coords, pkg_iso_bootable, std_catalog_1200_ready" })
    ])
}

#[derive(Deserialize)]
struct FmtRequest {
    code: String,
}

#[derive(Serialize)]
struct FmtResponse {
    success: bool,
    formatted: String,
    changed: bool,
    max_columns: u32,
    ast_verified: bool,
    error: Option<String>,
}

async fn fmt_handler(Json(req): Json<FmtRequest>) -> impl IntoResponse {
    match compiler::format_lumex_source(&req.code) {
        Ok(formatted) => {
            let changed = formatted != req.code;
            Json(FmtResponse {
                success: true,
                formatted,
                changed,
                max_columns: 80,
                ast_verified: true,
                error: None,
            })
        }
        Err(e) => Json(FmtResponse {
            success: false,
            formatted: req.code,
            changed: false,
            max_columns: 80,
            ast_verified: false,
            error: Some(e),
        }),
    }
}
