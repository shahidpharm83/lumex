# Section 2: Flutter-Style Project Scaffolding (lib/shared, lib/frontend, lib/backend + 8 Platforms)

```
my_lumex_app/
├── lumex.toml                                  # Workspace config (targets, 240Hz cap, --min-size, plugins)
├── lumex.lock                                  # Locked SDK & package versions
├── README.md                                   # Project quickstart
├── .env.example                                # DB_URI, API_BASE_URL, JWT_SECRET, AI_KEY
│
├── lib/                                        # Single source of truth (Flutter-style lib/)
│   ├── main.lumex                              # Universal entry: routes to frontend app or backend server
│   ├── shared/                                 # Shared models, wire contracts, validators & crypto helpers
│   │   ├── models/                             # user_model.lumex, order_model.lumex
│   │   ├── contracts/                          # auth_contract.lumex, order_contract.lumex
│   │   ├── validation/                         # input_guards.lumex
│   │   └── security/                           # crypto_helpers.lumex
│   ├── frontend/                               # 240Hz cross-platform UI, themes, stores, widgets & screens
│   │   ├── frontend_app.lumex                  # Root UI shell, router & platform theme resolver
│   │   ├── theme/                              # app_colors.lumex, app_typography.lumex, platform_theme.lumex
│   │   ├── state/                              # auth_store.lumex, order_store.lumex, offline_sync_store.lumex
│   │   ├── services/                           # api_client.lumex, local_ai_client.lumex
│   │   ├── widgets/                            # adaptive_scaffold.lumex, primary_button.lumex, order_list_tile.lumex
│   │   └── screens/                            # splash_screen.lumex, home_screen.lumex, order_detail_screen.lumex
│   └── backend/                                # Fullstack server (DB pool, ORM, REST, WS, cache, jobs & RAG)
│       ├── server_main.lumex                   # http_server, router_new, http_listen
│       ├── config/                             # db_pool.lumex
│       ├── migrations/                         # 001_init_users.sql, 002_init_orders.sql
│       ├── middleware/                         # auth_rbac_mw.lumex, rate_security_mw.lumex
│       ├── repositories/                       # user_repo.lumex, order_repo.lumex
│       ├── services/                           # order_service.lumex, realtime_hub.lumex, rag_ai_service.lumex
│       └── routes/                             # health_routes.lumex, auth_routes.lumex, order_routes.lumex
│
├── android/                                    # Default Android folder (android_target.toml, android_main.lumex, res/)
├── ios/                                        # Default iOS folder (ios_target.toml, ios_main.lumex, Assets.lxassets/)
├── windows/                                    # Default Windows folder (windows_target.toml, windows_main.lumex, resources/)
├── linux/                                      # Default Linux folder (linux_target.toml, linux_main.lumex, packaging/)
├── macos/                                      # Default macOS folder (macos_target.toml, macos_main.lumex, Resources/)
├── harmonyos/                                  # Default HarmonyOS folder (harmonyos_target.toml, harmonyos_main.lumex, module.lumex.json)
├── embedded/                                   # Default Embedded/IoT folder (embedded_target.toml, embedded_main.lumex, board_pins.lumex)
├── web/                                        # Default Web/WASM folder (web_target.toml, web_main.lumex, index.html, manifest.json)
├── assets/                                     # Shared images/, fonts/, locales/ (en, bn, es, ar, hi, zh, ja)
└── test/                                       # Unit, UI render, backend API & 240Hz frame_budget_bench.lumex
```
