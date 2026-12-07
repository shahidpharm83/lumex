const FULL_UI_CATALOG_CODE = `module lessons.l05_all_ui_components_catalog

// tutorials/05_all_ui_components_catalog.lumex
// SDK Tutorial Module 5: Full UI Component Showcase (Lumex-native UI patterns)
// with var management, navigation, overlays, form controls, data list/table & 240Hz adaptive UI.

store FullUiCatalogStore {
  state search_query: String = ""
  state selected_role: String = "QA Lead"
  state notifications_on: Bool = true
  state accepted_policy: Bool = true
  state zoom_level: Float = 1.0
  state active_tab_idx: Int = 0
  state drawer_open: Bool = false
  state modal_visible: Bool = false
  state progress_ratio: Float = 0.65
  state records: List<String> = ["REC-101 | Ready", "REC-102 | Verified", "REC-103 | Synced"]

  fn submit_new_record() -> Void {
    let clean: String = str_trim(search_query)
    if str_len(clean) == 0 {
      SnackBar("Please enter a record code first")
      return
    }
    list_push(records, clean)
    search_query = ""
    SnackBar("Inserted: " + clean)
  }

  fn open_confirm_dialog() -> Void {
    AlertDialog("Export all visible UI records?", () => {
      print("Export confirmed for " + str(list_len(records)) + " records")
      SnackBar("Exported records")
    })
  }
}

screen AllUiComponentsScreen(fps_cap: 240) {
  Scaffold(fps_cap: 240) {
    let width_dp: Float = view_width()
    let wide_layout: Bool = width_dp >= 768.0

    Container(pad: 16.0) {
      Column(gap: 12.0) {
        Row(gap: 10.0) {
          Button("Menu", on_tap: () => {
            FullUiCatalogStore.drawer_open = !FullUiCatalogStore.drawer_open
          })
          Text("Lumex Full UI Catalog", size: 22.0)
          Badge("240Hz")
          CircularProgressIndicator(size: 20.0)
          Spacer(height: 1.0)
          Button("Modal", on_tap: () => {
            FullUiCatalogStore.modal_visible = true
          })
          Button("Confirm", on_tap: () => {
            FullUiCatalogStore.open_confirm_dialog()
          })
        }

        Divider(thickness: 1.0)
        Tabs(["Components", "Forms & Input", "Data & Canvas"], FullUiCatalogStore.active_tab_idx)
        LinearProgressIndicator(pct: FullUiCatalogStore.progress_ratio)

        card(pad: 12.0) {
          Column(gap: 10.0) {
            Row(gap: 10.0) {
              TextField(value: FullUiCatalogStore.search_query, hint: "New record or filter...")
              Button("Add Record", on_tap: () => {
                FullUiCatalogStore.submit_new_record()
              })
            }
            Row(gap: 14.0) {
              Switch(checked: FullUiCatalogStore.notifications_on)
              Text("Notifications", size: 14.0)
              Checkbox(checked: FullUiCatalogStore.accepted_policy)
              Text("Policy Accepted", size: 14.0)
              Radio("QA Lead", selected: FullUiCatalogStore.selected_role == "QA Lead")
              Radio("Architect", selected: FullUiCatalogStore.selected_role == "Architect")
              Slider(value: FullUiCatalogStore.zoom_level, min: 0.5, max: 2.0)
            }
            Dropdown(["All Items", "Active Only", "Archived"], 0)
          }
        }

        if wide_layout {
          GridView(cols: 2, gap: 12.0) {
            card(pad: 12.0) {
              Text("Recycled List View", size: 16.0)
              ListView(items: FullUiCatalogStore.records, recycle: true)
            }
            card(pad: 12.0) {
              Text("Preview & Media Card", size: 16.0)
              Image("assets/preview.png")
            }
          }
        } else {
          ScrollView {
            Column(gap: 10.0) {
              card(pad: 12.0) {
                ListView(items: FullUiCatalogStore.records, recycle: true)
              }
              card(pad: 12.0) {
                Image("assets/preview.png")
              }
            }
          }
        }

        Drawer(open: FullUiCatalogStore.drawer_open) {
          Container(pad: 16.0) {
            Text("Navigation Drawer", size: 18.0)
            Button("Close Drawer", on_tap: () => {
              FullUiCatalogStore.drawer_open = false
            })
          }
        }

        Dialog(open: FullUiCatalogStore.modal_visible) {
          Container(pad: 16.0) {
            Text("Modal Dialog", size: 18.0)
            Text("Supports keyboard, touch, hot reload & 240Hz frame pacing.", size: 13.0)
            Button("Close Modal", on_tap: () => {
              FullUiCatalogStore.modal_visible = false
            })
          }
        }
      }
    }
  }
}`;
