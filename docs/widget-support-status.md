# Lumex UI: Flutter widget support status

Generated from `public/widget-catalog.json` (Flutter 3.47 API: non-abstract widgets), `docs/widget-coverage-ledger.md`, the `material_alias` table in `sdk-rust/src/lumex_ir.rs`, and the props/events the native renderer actually reads (`sdk-rust/src/lumex_native*`, `lumex_style.rs`).

## Tiers

- **Full**: renders natively and the renderer reads every required property and at least 90% of optional properties and events.
- **Partial**: renders natively (or with Material styling) but some properties or events are ignored.
- **Not implemented**: accepted by the compiler but rendered as a plain Column/Row pass-through (children only, no widget behaviour).

| Tier | Widgets |
|---|---|
| Full | 125 |
| Partial | 348 |
| Not implemented | 66 |
| **Total** | **539** |

## By category

| Category | Full | Partial | Not implemented |
|---|---|---|---|
| app_structure_navigation | 0 | 10 | 2 |
| async_state_navigation_accessibility | 0 | 1 | 12 |
| buttons_selection_controls | 0 | 25 | 0 |
| cards_lists_chips_data_display | 0 | 20 | 2 |
| cupertino | 1 | 50 | 7 |
| dialogs_sheets_progress_ink | 0 | 13 | 3 |
| gestures_focus_drag_drop | 2 | 6 | 8 |
| implicit_explicit_animations | 0 | 11 | 5 |
| input | 3 | 0 | 0 |
| layout_sizing_positioning | 9 | 19 | 8 |
| material | 86 | 29 | 0 |
| navigation | 1 | 0 | 0 |
| new_notable_in_flutter_3_47 | 0 | 1 | 3 |
| scrolling_lists_grids_slivers | 0 | 10 | 9 |
| text_inputs_forms | 0 | 6 | 1 |
| text_typography_images_visual_effects | 1 | 14 | 6 |
| widgets | 22 | 133 | 0 |

## Caveats

- Coverage is matched by property **name**: a name counts as handled if the renderer reads it for that widget's native kind or in shared code. It does not prove every value/enum behaves exactly like Flutter.
- Flutter widgets have no public methods; imperative APIs live on controllers/State (`ScrollController`, `TextEditingController`, `AnimationController`, `TabController`...). Those are not counted here.
- Widget-typed properties (`body`, `appBar`, `leading`, `actions`...) count as handled because they compile to ordinary children; the renderer does not place them by slot name.
- Pass-through widgets render as a Column. They rank Partial only when generic style props (padding, color, width...) cover 80%+ of their properties (e.g. Padding, SizedBox); otherwise Not implemented.
- Flutter-style values (`EdgeInsets.*`, `BoxDecoration`, `BoxConstraints`, `TextStyle`, `ButtonStyle`/`styleFrom`, `InputDecoration`, shapes, `Color(...)`, enums, `Icon(Icons.x)`, `Duration`) are lowered once in `sdk-rust/src/lumex_ir/flutter.rs`; the props they carry count as handled.
- Android rendering is not verified in this environment (no NDK).

## Full (125)

| Widget | Category | Ledger status | Native kind | Required | Optional | Events | Missing (first 8) |
|---|---|---|---|---|---|---|---|
| AboutDialog | material | native (alias) | AlertDialog | 0/0 | 1/1 | 0/0 | - |
| AboutListTile | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| AbsorbPointer | gestures_focus_drag_drop | native (gesture) | AbsorbPointer | 0/0 | 4/4 | 0/0 | - |
| ActionIconTheme | material | native (theme default) | ActionIconTheme | 0/0 | 1/1 | 0/0 | - |
| AlignTransition | widgets | native (alias) | AnimatedAlign | 0/0 | 1/1 | 0/0 | - |
| AnimatedFractionallySizedBox | widgets | native (alias) | FractionallySizedBox | 0/0 | 1/1 | 0/0 | - |
| AnimatedGrid | widgets | native (alias) | GridView | 0/0 | 1/1 | 0/0 | - |
| AnimatedIcon | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| AnimatedList | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| AnimatedTheme | material | native (theme default) | AnimatedTheme | 0/0 | 1/1 | 0/0 | - |
| BackButton | material | native (alias) | IconButton | 0/0 | 1/1 | 0/0 | - |
| BackButtonIcon | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| BadgeTheme | material | native (theme default) | BadgeTheme | 0/0 | 1/1 | 0/0 | - |
| BottomNavigationBarTheme | material | native (theme default) | BottomNavigationBarTheme | 0/0 | 1/1 | 0/0 | - |
| Button | input | native | Button | 1/1 | 2/2 | 1/1 | - |
| ButtonBarTheme | material | native (theme default) | ButtonBarTheme | 0/0 | 1/1 | 0/0 | - |
| ButtonTheme | material | native (theme default) | ButtonTheme | 0/0 | 1/1 | 0/0 | - |
| CalendarDatePicker | material | native (alias) | DatePicker | 0/0 | 1/1 | 0/0 | - |
| CarouselView | material | native (alias) | PageView | 0/0 | 1/1 | 0/0 | - |
| CheckboxMenuButton | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| CheckboxTheme | material | native (theme default) | CheckboxTheme | 0/0 | 1/1 | 0/0 | - |
| CheckedPopupMenuItem | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| ChipTheme | material | native (theme default) | ChipTheme | 0/0 | 1/1 | 0/0 | - |
| CloseButton | material | native (alias) | IconButton | 0/0 | 1/1 | 0/0 | - |
| CloseButtonIcon | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| Column | layout_sizing_positioning | native | Column | 0/0 | 9/9 | 0/0 | - |
| CupertinoTheme | cupertino | native (theme default) | CupertinoTheme | 0/0 | 1/1 | 0/0 | - |
| DataTableTheme | material | native (theme default) | DataTableTheme | 0/0 | 1/1 | 0/0 | - |
| DatePickerDialog | material | native (alias) | DatePicker | 0/0 | 1/1 | 0/0 | - |
| DatePickerTheme | material | native (theme default) | DatePickerTheme | 0/0 | 1/1 | 0/0 | - |
| DateRangePickerDialog | material | native (alias) | DatePicker | 0/0 | 1/1 | 0/0 | - |
| Directionality | widgets | native (theme default) | Column | 0/0 | 1/1 | 0/0 | - |
| DividerTheme | material | native (theme default) | DividerTheme | 0/0 | 1/1 | 0/0 | - |
| DrawerButton | material | native (alias) | IconButton | 0/0 | 1/1 | 0/0 | - |
| DrawerButtonIcon | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| DrawerTheme | material | native (theme default) | DrawerTheme | 0/0 | 1/1 | 0/0 | - |
| Dropdown | input | native (alias) | DropdownButton | 2/2 | 1/1 | 1/1 | - |
| DropdownButtonFormField | material | native (alias) | DropdownButton | 0/0 | 1/1 | 0/0 | - |
| DropdownButtonHideUnderline | material | native (alias) | DropdownButton | 0/0 | 1/1 | 0/0 | - |
| DropdownMenuFormField | material | native (alias) | DropdownButton | 0/0 | 1/1 | 0/0 | - |
| DropdownMenuItem | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| DropdownMenuTheme | material | native (theme default) | DropdownMenuTheme | 0/0 | 1/1 | 0/0 | - |
| ElevatedButtonTheme | material | native (theme default) | ElevatedButtonTheme | 0/0 | 1/1 | 0/0 | - |
| EndDrawerButton | material | native (alias) | IconButton | 0/0 | 1/1 | 0/0 | - |
| EndDrawerButtonIcon | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| ErrorWidget | widgets | native (alias) | Text | 0/0 | 1/1 | 0/0 | - |
| ExpandIcon | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| Expanded | layout_sizing_positioning | native (alias) | Expanded | 1/1 | 2/2 | 0/0 | - |
| ExpansionTileTheme | material | native (theme default) | ExpansionTileTheme | 0/0 | 1/1 | 0/0 | - |
| FadeInImage | widgets | native (alias) | Image | 0/0 | 1/1 | 0/0 | - |
| FilledButtonTheme | material | native (theme default) | FilledButtonTheme | 0/0 | 1/1 | 0/0 | - |
| FittedBox | layout_sizing_positioning | native (alias) | FittedBox | 0/0 | 5/5 | 0/0 | - |
| Flexible | layout_sizing_positioning | native (alias) | Flexible | 1/1 | 3/3 | 0/0 | - |
| FlutterLogo | material | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| FractionalTranslation | widgets | native (alias) | Transform | 0/0 | 2/2 | 0/0 | - |
| IconButtonTheme | material | native (theme default) | IconButtonTheme | 0/0 | 1/1 | 0/0 | - |
| IconTheme | widgets | native (theme default) | IconTheme | 0/0 | 1/1 | 0/0 | - |
| IgnorePointer | gestures_focus_drag_drop | native (gesture) | IgnorePointer | 0/0 | 4/4 | 0/0 | - |
| ImageIcon | widgets | native (alias) | Icon | 0/0 | 1/1 | 0/0 | - |
| Ink | material | native (alias) | GestureDetector | 0/0 | 1/1 | 0/0 | - |
| InputDatePickerFormField | material | native (alias) | DatePicker | 0/0 | 1/1 | 0/0 | - |
| ListTileTheme | material | native (theme default) | ListTileTheme | 0/0 | 1/1 | 0/0 | - |
| ListWheelViewport | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| MaterialBannerTheme | material | native (theme default) | MaterialBannerTheme | 0/0 | 1/1 | 0/0 | - |
| MaterialButton | material | native (alias) | Button | 0/0 | 1/1 | 0/0 | - |
| MenuAcceleratorLabel | material | native (alias) | Text | 0/0 | 1/1 | 0/0 | - |
| MenuAnchor | material | native | MenuAnchor | 0/0 | 1/1 | 0/0 | - |
| MenuBarTheme | material | native (theme default) | MenuBarTheme | 0/0 | 1/1 | 0/0 | - |
| MenuButtonTheme | material | native (theme default) | MenuButtonTheme | 0/0 | 1/1 | 0/0 | - |
| MenuItemButton | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| MenuTheme | material | native (theme default) | MenuTheme | 0/0 | 1/1 | 0/0 | - |
| NavigationBarTheme | material | native (theme default) | NavigationBarTheme | 0/0 | 1/1 | 0/0 | - |
| NavigationDestination | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| NavigationDrawerDestination | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| NavigationDrawerTheme | material | native (theme default) | NavigationDrawerTheme | 0/0 | 1/1 | 0/0 | - |
| NavigationRailTheme | material | native (theme default) | NavigationRailTheme | 0/0 | 1/1 | 0/0 | - |
| NavigationToolbar | widgets | native (alias) | AppBar | 0/0 | 1/1 | 0/0 | - |
| NestedScrollViewViewport | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| OutlinedButtonTheme | material | native (theme default) | OutlinedButtonTheme | 0/0 | 1/1 | 0/0 | - |
| PopupMenuDivider | material | native (alias) | Divider | 0/0 | 1/1 | 0/0 | - |
| PopupMenuItem | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| PopupMenuTheme | material | native (theme default) | PopupMenuTheme | 0/0 | 1/1 | 0/0 | - |
| Positioned | layout_sizing_positioning | native (alias) | Positioned | 1/1 | 7/7 | 0/0 | - |
| PositionedDirectional | layout_sizing_positioning | native (alias) | Positioned | 1/1 | 7/7 | 0/0 | - |
| ProgressIndicatorTheme | material | native (theme default) | ProgressIndicatorTheme | 0/0 | 1/1 | 0/0 | - |
| RadioMenuButton | material | native (alias) | Radio | 0/0 | 1/1 | 0/0 | - |
| RadioTheme | material | native (theme default) | RadioTheme | 0/0 | 1/1 | 0/0 | - |
| RawAutocomplete | widgets | native (alias) | Autocomplete | 0/0 | 1/1 | 0/0 | - |
| RawChip | material | native (alias) | Chip | 0/0 | 1/1 | 0/0 | - |
| RawImage | widgets | native (alias) | Image | 0/0 | 1/1 | 0/0 | - |
| RawMaterialButton | material | native (alias) | Button | 0/0 | 1/1 | 0/0 | - |
| RawMenuAnchor | widgets | native (alias) | MenuAnchor | 0/0 | 1/1 | 0/0 | - |
| RefreshProgressIndicator | material | native (alias) | CircularProgressIndicator | 0/0 | 1/1 | 0/0 | - |
| ReorderableList | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| RotatedBox | text_typography_images_visual_effects | native (alias) | RotatedBox | 1/1 | 2/2 | 0/0 | - |
| Scrollable | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| ScrollbarTheme | material | native (theme default) | ScrollbarTheme | 0/0 | 1/1 | 0/0 | - |
| SearchBarTheme | material | native (theme default) | SearchBarTheme | 0/0 | 1/1 | 0/0 | - |
| SearchViewTheme | material | native (theme default) | SearchViewTheme | 0/0 | 1/1 | 0/0 | - |
| SegmentedButtonTheme | material | native (theme default) | SegmentedButtonTheme | 0/0 | 1/1 | 0/0 | - |
| SelectableText | material | native (alias) | Text | 0/0 | 1/1 | 0/0 | - |
| SimpleDialogOption | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| SliderTheme | material | native (theme default) | SliderTheme | 0/0 | 1/1 | 0/0 | - |
| SliverAnimatedGrid | widgets | native (alias) | GridView | 0/0 | 1/1 | 0/0 | - |
| SliverAnimatedList | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| SliverReorderableList | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| SliverVariedExtentList | widgets | native (alias) | ListView | 0/0 | 1/1 | 0/0 | - |
| SnackBarAction | material | native (alias) | Button | 0/0 | 1/1 | 0/0 | - |
| Spacer | layout_sizing_positioning | native | Spacer | 0/0 | 2/2 | 0/0 | - |
| Stack | layout_sizing_positioning | native | Stack | 0/0 | 6/6 | 0/0 | - |
| SubmenuButton | material | native (alias) | ListTile | 0/0 | 1/1 | 0/0 | - |
| SwitchTheme | material | native (theme default) | SwitchTheme | 0/0 | 1/1 | 0/0 | - |
| SwitchTile | input | native (alias) | SwitchTile | 2/2 | 1/1 | 1/1 | - |
| Tab | material | native (alias) | Button | 0/0 | 1/1 | 0/0 | - |
| Table | layout_sizing_positioning | native | Table | 0/0 | 8/8 | 0/0 | - |
| Tabs | navigation | native | Tabs | 2/2 | 0/0 | 1/1 | - |
| TextButtonTheme | material | native (theme default) | TextButtonTheme | 0/0 | 1/1 | 0/0 | - |
| TextSelectionTheme | material | native (theme default) | TextSelectionTheme | 0/0 | 1/1 | 0/0 | - |
| Theme | material | native (theme default) | Theme | 0/0 | 1/1 | 0/0 | - |
| TimePickerDialog | material | native (alias) | TimePicker | 0/0 | 1/1 | 0/0 | - |
| TimePickerTheme | material | native (theme default) | TimePickerTheme | 0/0 | 1/1 | 0/0 | - |
| ToggleButtons | material | native | ToggleButtons | 0/0 | 1/1 | 0/0 | - |
| ToggleButtonsTheme | material | native (theme default) | ToggleButtonsTheme | 0/0 | 1/1 | 0/0 | - |
| TooltipTheme | material | native (theme default) | TooltipTheme | 0/0 | 1/1 | 0/0 | - |
| YearPicker | material | native (alias) | DatePicker | 0/0 | 1/1 | 0/0 | - |

## Partial (348)

| Widget | Category | Ledger status | Native kind | Required | Optional | Events | Missing (first 8) |
|---|---|---|---|---|---|---|---|
| ActionChip | cards_lists_chips_data_display | native (alias) | Chip | 1/1 | 11/26 | 2/3 | labelStyle, deleteIconColor, deleteButtonTooltipMessage, focusNode, autofocus, disabledColor, selectedColor, visualDensity (+8) |
| ActionListener | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Actions | gestures_focus_drag_drop | native | Actions | 2/4 | 1/3 | 0/0 | shortcuts, bindings, dispatcher, debugLabel |
| AdaptiveTextSelectionToolbar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AlertDialog | dialogs_sheets_progress_ink | native | AlertDialog | 0/0 | 16/27 | 0/0 | iconPadding, titleTextStyle, contentTextStyle, actionsAlignment, actionsOverflowAlignment, actionsOverflowDirection, actionsOverflowButtonSpacing, shadowColor (+3) |
| AlertDialogAdaptive | dialogs_sheets_progress_ink | native (alias) | AlertDialog | 0/0 | 16/27 | 0/0 | iconPadding, titleTextStyle, contentTextStyle, actionsAlignment, actionsOverflowAlignment, actionsOverflowDirection, actionsOverflowButtonSpacing, shadowColor (+3) |
| Align | layout_sizing_positioning | native (alias) | Align | 0/0 | 4/5 | 0/0 | heightFactor |
| AndroidView | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AndroidViewSurface | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedAlign | implicit_explicit_animations | native (animation clock) | AnimatedAlign | 2/2 | 4/5 | 0/1 | heightFactor, onEnd |
| AnimatedContainer | implicit_explicit_animations | native (animation clock) | AnimatedContainer | 1/1 | 12/13 | 0/1 | transform, onEnd |
| AnimatedDefaultTextStyle | implicit_explicit_animations | native (theme default) | AnimatedDefaultTextStyle | 3/3 | 6/7 | 0/1 | textWidthBasis, onEnd |
| AnimatedModalBarrier | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedOpacity | implicit_explicit_animations | native (animation clock) | AnimatedOpacity | 2/2 | 3/4 | 0/1 | alwaysIncludeSemantics, onEnd |
| AnimatedPhysicalModel | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedPositioned | implicit_explicit_animations | mapped (layout only) | Column | 2/2 | 8/8 | 0/1 | onEnd |
| AnimatedPositionedDirectional | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedRotation | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedScale | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedSize | implicit_explicit_animations | native (animation clock) | AnimatedSize | 1/1 | 6/6 | 0/1 | onEnd |
| AnimatedSlide | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AnimatedSwitcher | implicit_explicit_animations | native (animation clock) | AnimatedSwitcher | 1/1 | 5/5 | 0/2 | transitionBuilder, layoutBuilder |
| AnnotatedRegion | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| AppBar | app_structure_navigation | native | AppBar | 0/0 | 10/18 | 0/1 | automaticallyImplyLeading, flexibleSpace, scrolledUnderElevation, shadowColor, surfaceTintColor, iconTheme, titleSpacing, toolbarHeight (+1) |
| AppKitView | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AspectRatio | layout_sizing_positioning | native (alias) | AspectRatio | 0/1 | 2/2 | 0/0 | aspectRatio |
| Autocomplete | text_inputs_forms | native | Autocomplete | 0/1 | 1/7 | 1/1 | optionsBuilder, displayStringForOption, fieldViewBuilder, optionsViewBuilder, optionsMaxHeight, optionsViewOpenDirection, initialValue |
| AutocompleteHighlightedOption | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AutofillGroup | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| AutomaticKeepAlive | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| BackButtonListener | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Badge | cards_lists_chips_data_display | native | Badge | 1/1 | 8/12 | 0/0 | textColor, smallSize, largeSize, offset |
| BadgeCount | cards_lists_chips_data_display | native (alias) | Badge | 1/1 | 8/12 | 0/0 | textColor, smallSize, largeSize, offset |
| Banner | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| BlockSemantics | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| BottomNavigationBar | app_structure_navigation | native (alias) | NavigationBar | 0/1 | 4/13 | 1/1 | items, currentIndex, type, fixedColor, selectedItemColor, unselectedItemColor, selectedFontSize, unselectedFontSize (+2) |
| BottomSheet | dialogs_sheets_progress_ink | native | BottomSheet | 0/0 | 7/12 | 0/4 | animationController, enableDrag, dragHandleColor, dragHandleSize, shadowColor, onClosing, builder, onDragStart (+1) |
| Builder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ButtonBar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Card | cards_lists_chips_data_display | native | Card | 0/0 | 7/11 | 0/0 | shadowColor, surfaceTintColor, borderOnForeground, semanticContainer |
| CardFilled | cards_lists_chips_data_display | native (alias) | Card | 0/0 | 7/11 | 0/0 | shadowColor, surfaceTintColor, borderOnForeground, semanticContainer |
| CardOutlined | cards_lists_chips_data_display | native (alias) | Card | 0/0 | 7/11 | 0/0 | shadowColor, surfaceTintColor, borderOnForeground, semanticContainer |
| Center | layout_sizing_positioning | native (alias) | Center | 0/0 | 4/5 | 0/0 | heightFactor |
| Checkbox | buttons_selection_controls | native | Checkbox | 1/1 | 7/20 | 1/2 | tristate, activeColor, checkColor, focusColor, hoverColor, overlayColor, splashRadius, materialTapTargetSize (+6) |
| CheckboxListTile | buttons_selection_controls | native (composed) | CheckboxListTile | 1/1 | 7/20 | 1/2 | tristate, activeColor, checkColor, focusColor, hoverColor, overlayColor, splashRadius, materialTapTargetSize (+6) |
| CheckedModeBanner | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Chip | cards_lists_chips_data_display | native | Chip | 1/1 | 11/26 | 2/3 | labelStyle, deleteIconColor, deleteButtonTooltipMessage, focusNode, autofocus, disabledColor, selectedColor, visualDensity (+8) |
| ChoiceChip | cards_lists_chips_data_display | native (alias) | Chip | 1/1 | 11/26 | 2/3 | labelStyle, deleteIconColor, deleteButtonTooltipMessage, focusNode, autofocus, disabledColor, selectedColor, visualDensity (+8) |
| CircleAvatar | cards_lists_chips_data_display | native | CircleAvatar | 0/0 | 5/9 | 0/2 | backgroundImage, foregroundImage, minRadius, maxRadius, onBackgroundImageError, onForegroundImageError |
| CircularProgressIndicator | dialogs_sheets_progress_ink | native | CircularProgressIndicator | 0/0 | 6/10 | 0/0 | valueColor, strokeAlign, semanticsValue, strokeCap |
| CircularProgressIndicatorAdaptive | dialogs_sheets_progress_ink | native (alias) | CircularProgressIndicator | 0/0 | 6/10 | 0/0 | valueColor, strokeAlign, semanticsValue, strokeCap |
| ClipOval | text_typography_images_visual_effects | native (alias) | Column | 0/0 | 4/5 | 0/0 | clipper |
| ClipPath | text_typography_images_visual_effects | native (alias) | Column | 0/0 | 4/5 | 0/0 | clipper |
| ClipRRect | text_typography_images_visual_effects | native (alias) | Column | 0/0 | 4/5 | 0/0 | clipper |
| ClipRSuperellipse | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| ClipRect | text_typography_images_visual_effects | native (alias) | Column | 0/0 | 4/5 | 0/0 | clipper |
| ColoredBox | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| CompositedTransformFollower | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| CompositedTransformTarget | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| ConstrainedBox | layout_sizing_positioning | native (alias) | Column | 1/1 | 2/2 | 0/0 | - |
| ConstraintsTransformBox | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| Container | layout_sizing_positioning | native (alias) | Column | 0/0 | 12/14 | 0/0 | transform, transformAlignment |
| CupertinoActionSheet | cupertino | mapped (Material styling) | BottomSheet | 0/0 | 4/7 | 0/0 | messageScrollController, actionScrollController, cancelButton |
| CupertinoActionSheetAction | cupertino | mapped (Material styling) | Button | 0/0 | 1/1 | 0/0 | - |
| CupertinoActivityIndicator | cupertino | mapped (Material styling) | CircularProgressIndicator | 0/0 | 3/4 | 0/0 | animating |
| CupertinoAdaptiveTextSelectionToolbar | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoAlertDialog | cupertino | mapped (Material styling) | AlertDialog | 0/0 | 4/8 | 0/0 | scrollController, actionScrollController, insetAnimationDuration, insetAnimationCurve |
| CupertinoButton | cupertino | mapped (Material styling) | Button | 1/1 | 5/8 | 1/1 | disabledColor, minSize, pressedOpacity |
| CupertinoButtonFilled | cupertino | mapped (Material styling) | Button | 1/1 | 5/8 | 1/1 | disabledColor, minSize, pressedOpacity |
| CupertinoCheckbox | cupertino | mapped (Material styling) | Checkbox | 0/0 | 1/1 | 0/0 | - |
| CupertinoContextMenu | cupertino | mapped (Material styling) | MenuAnchor | 2/2 | 1/2 | 0/0 | enableHapticFeedback |
| CupertinoContextMenuAction | cupertino | mapped (Material styling) | Button | 0/0 | 1/1 | 0/0 | - |
| CupertinoDatePicker | cupertino | mapped (Material styling) | DatePicker | 0/0 | 3/14 | 0/1 | mode, initialDateTime, minimumDate, maximumDate, minimumYear, maximumYear, minuteInterval, use24hFormat (+4) |
| CupertinoDesktopTextSelectionToolbar | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoDesktopTextSelectionToolbarButton | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoDialogAction | cupertino | mapped (Material styling) | Button | 0/0 | 1/1 | 0/0 | - |
| CupertinoExpansionTile | cupertino | mapped (Material styling) | ExpansionTile | 0/0 | 1/1 | 0/0 | - |
| CupertinoFocusHalo | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoFormRow | cupertino | mapped (Material styling) | Row | 0/0 | 1/1 | 0/0 | - |
| CupertinoFormSection | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoFullscreenDialogTransition | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoLinearActivityIndicator | cupertino | mapped (Material styling) | LinearProgressIndicator | 0/0 | 1/1 | 0/0 | - |
| CupertinoListTile | cupertino | mapped (Material styling) | ListTile | 1/1 | 6/10 | 1/1 | additionalInfo, backgroundColorActivated, leadingSize, leadingToTitle |
| CupertinoListTileChevron | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoListTileNotched | cupertino | mapped (Material styling) | ListTile | 1/1 | 6/10 | 1/1 | additionalInfo, backgroundColorActivated, leadingSize, leadingToTitle |
| CupertinoMagnifier | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoMenuAnchor | cupertino | mapped (Material styling) | MenuAnchor | 0/0 | 1/1 | 0/0 | - |
| CupertinoMenuItem | cupertino | mapped (Material styling) | ListTile | 0/0 | 1/1 | 0/0 | - |
| CupertinoNavigationBar | cupertino | mapped (Material styling) | AppBar | 0/0 | 6/13 | 0/0 | automaticallyImplyLeading, automaticallyImplyMiddle, previousPageTitle, middle, brightness, transitionBetweenRoutes, heroTag |
| CupertinoNavigationBarBackButton | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoPageScaffold | cupertino | mapped (Material styling) | Scaffold | 1/1 | 3/4 | 0/0 | resizeToAvoidBottomInset |
| CupertinoPageTransition | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoPickerDefaultSelectionOverlay | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoPopupSurface | cupertino | mapped (Material styling) | Card | 0/0 | 1/1 | 0/0 | - |
| CupertinoRadio | cupertino | mapped (Material styling) | Radio | 0/0 | 1/1 | 0/0 | - |
| CupertinoSearchTextField | cupertino | mapped (Material styling) | SearchBar | 0/0 | 10/21 | 3/4 | controller, placeholderStyle, keyboardType, itemColor, itemSize, prefixInsets, suffixInsets, suffixMode (+4) |
| CupertinoSegmentedControl | cupertino | mapped (Material styling) | SegmentedButton | 1/1 | 4/7 | 0/1 | unselectedColor, selectedColor, pressedColor, onValueChanged |
| CupertinoSheetTransition | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoSlider | cupertino | mapped (Material styling) | Slider | 1/1 | 4/6 | 1/3 | activeColor, thumbColor, onChangeStart, onChangeEnd |
| CupertinoSlidingSegmentedControl | cupertino | mapped (Material styling) | SegmentedButton | 1/1 | 4/5 | 0/1 | thumbColor, onValueChanged |
| CupertinoSliverNavigationBar | cupertino | mapped (Material styling) | AppBar | 0/0 | 6/16 | 0/0 | largeTitle, automaticallyImplyLeading, automaticallyImplyTitle, alwaysShowMiddle, previousPageTitle, middle, brightness, transitionBetweenRoutes (+2) |
| CupertinoSpellCheckSuggestionsToolbar | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoSwitch | cupertino | mapped (Material styling) | Switch | 1/1 | 1/11 | 1/2 | activeTrackColor, inactiveTrackColor, thumbColor, focusColor, offLabelColor, onLabelColor, focusNode, autofocus (+3) |
| CupertinoTabBar | cupertino | mapped (Material styling) | NavigationBar | 0/1 | 5/8 | 1/1 | items, currentIndex, activeColor, inactiveColor |
| CupertinoTabView | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoTextField | cupertino | mapped (Material styling) | TextFormField | 0/0 | 12/32 | 3/6 | controller, focusNode, placeholderStyle, prefixMode, suffixMode, clearButtonMode, keyboardType, textInputAction (+15) |
| CupertinoTextFormFieldRow | cupertino | mapped (Material styling) | TextFormField | 0/0 | 12/32 | 3/6 | controller, focusNode, placeholderStyle, prefixMode, suffixMode, clearButtonMode, keyboardType, textInputAction (+15) |
| CupertinoTextMagnifier | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoTextSelectionToolbar | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoTextSelectionToolbarButton | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CupertinoTimerPicker | cupertino | mapped (Material styling) | TimePicker | 0/0 | 4/9 | 0/1 | mode, initialTimerDuration, minuteInterval, secondInterval, selectionOverlay, onTimerDurationChanged |
| CupertinoUserInterfaceLevel | cupertino | mapped (Material styling) | Column | 0/0 | 1/1 | 0/0 | - |
| CustomScrollView | scrolling_lists_grids_slivers | mapped (layout only) | ListView | 0/0 | 5/11 | 0/0 | controller, primary, physics, shrinkWrap, anchor, cacheExtent |
| DataTable | cards_lists_chips_data_display | native | DataTable | 1/2 | 15/19 | 1/1 | rows, dataRowMaxHeight, dataTextStyle, headingTextStyle, checkboxHorizontalMargin |
| DecoratedBoxTransition | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DecoratedSliver | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| DefaultAssetBundle | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DefaultSelectionStyle | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DefaultTabController | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DefaultTextEditingShortcuts | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DefaultTextHeightBehavior | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DefaultTextStyle | text_typography_images_visual_effects | native (theme default) | DefaultTextStyle | 2/2 | 5/7 | 0/0 | textWidthBasis, textHeightBehavior |
| DefaultTextStyleTransition | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DesktopTextSelectionToolbar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DesktopTextSelectionToolbarButton | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DeviceOrientationBuilder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Dialog | dialogs_sheets_progress_ink | native (alias) | AlertDialog | 0/0 | 8/12 | 0/0 | shadowColor, surfaceTintColor, insetAnimationDuration, insetAnimationCurve |
| DialogFullscreen | dialogs_sheets_progress_ink | native (alias) | AlertDialog | 0/0 | 8/12 | 0/0 | shadowColor, surfaceTintColor, insetAnimationDuration, insetAnimationCurve |
| Dismissible | gestures_focus_drag_drop | native (gesture) | Dismissible | 2/2 | 2/8 | 0/4 | secondaryBackground, resizeDuration, dismissThresholds, movementDuration, crossAxisEndOffset, behavior, onDismissed, confirmDismiss (+2) |
| DisplayFeatureSubScreen | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Divider | cards_lists_chips_data_display | native | Divider | 0/0 | 4/7 | 0/0 | thickness, indent, endIndent |
| DragTarget | gestures_focus_drag_drop | native (gesture) | DragTarget | 0/0 | 1/2 | 0/5 | hitTestBehavior, builder, onWillAcceptWithDetails, onAcceptWithDetails, onLeave, onMove |
| Draggable | gestures_focus_drag_drop | native (gesture) | Draggable | 2/2 | 2/8 | 0/5 | axis, childWhenDragging, feedbackOffset, dragAnchorStrategy, maxSimultaneousDrags, hitTestBehavior, onDragStarted, onDragUpdate (+3) |
| DraggableScrollableActuator | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DraggableScrollableSheet | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Drawer | app_structure_navigation | native | Drawer | 0/0 | 7/10 | 0/0 | shadowColor, surfaceTintColor, semanticLabel |
| DrawerController | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DrawerHeader | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| DropdownButton | buttons_selection_controls | native | DropdownButton | 0/1 | 10/23 | 2/2 | items, selectedItemBuilder, disabledHint, iconDisabledColor, iconEnabledColor, isDense, isExpanded, itemHeight (+6) |
| DropdownMenu | buttons_selection_controls | native | DropdownMenu | 0/1 | 8/23 | 1/1 | dropdownMenuEntries, menuHeight, leadingIcon, trailingIcon, selectedTrailingIcon, enableFilter, enableSearch, keyboardType (+8) |
| DualTransitionBuilder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| EditableText | text_typography_images_visual_effects | native (alias) | TextField | 1/5 | 4/11 | 2/6 | controller, focusNode, cursorColor, backgroundCursorColor, obscureText, keyboardType, minLines, readOnly (+7) |
| ElevatedButton | buttons_selection_controls | native (alias) | Button | 1/1 | 3/6 | 2/4 | focusNode, autofocus, statesController, onHover, onFocusChange |
| ExcludeFocus | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ExcludeFocusTraversal | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Expansible | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ExpansionTile | cards_lists_chips_data_display | native | ExpansionTile | 1/1 | 11/22 | 1/1 | initiallyExpanded, maintainState, expandedCrossAxisAlignment, expandedAlignment, collapsedBackgroundColor, textColor, collapsedTextColor, collapsedIconColor (+3) |
| FadeTransition | implicit_explicit_animations | native (alias) | AnimatedOpacity | 2/5 | 4/7 | 0/0 | turns, position, sizeFactor, axis, axisAlignment, filterQuality |
| FilledButton | buttons_selection_controls | native (alias) | Button | 1/1 | 3/6 | 2/4 | focusNode, autofocus, statesController, onHover, onFocusChange |
| FilledButtonTonal | buttons_selection_controls | native (alias) | Button | 1/1 | 3/6 | 2/4 | focusNode, autofocus, statesController, onHover, onFocusChange |
| FilterChip | cards_lists_chips_data_display | native (alias) | Chip | 1/1 | 11/26 | 2/3 | labelStyle, deleteIconColor, deleteButtonTooltipMessage, focusNode, autofocus, disabledColor, selectedColor, visualDensity (+8) |
| Flex | layout_sizing_positioning | native (alias) | Column | 1/1 | 10/10 | 0/0 | - |
| FlexibleSpaceBar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| FlexibleSpaceBarSettings | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| FloatingActionButton | buttons_selection_controls | native (alias) | Button | 1/1 | 9/20 | 1/1 | focusColor, hoverColor, splashColor, heroTag, focusElevation, hoverElevation, highlightElevation, disabledElevation (+3) |
| FloatingActionButtonExtended | buttons_selection_controls | native (alias) | Button | 1/1 | 9/20 | 1/1 | focusColor, hoverColor, splashColor, heroTag, focusElevation, hoverElevation, highlightElevation, disabledElevation (+3) |
| FloatingActionButtonLarge | buttons_selection_controls | native (alias) | Button | 1/1 | 9/20 | 1/1 | focusColor, hoverColor, splashColor, heroTag, focusElevation, hoverElevation, highlightElevation, disabledElevation (+3) |
| FloatingActionButtonSmall | buttons_selection_controls | native (alias) | Button | 1/1 | 9/20 | 1/1 | focusColor, hoverColor, splashColor, heroTag, focusElevation, hoverElevation, highlightElevation, disabledElevation (+3) |
| FocusableActionDetector | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| FormField | text_inputs_forms | native (alias) | TextFormField | 0/0 | 2/5 | 0/3 | initialValue, autovalidateMode, restorationId, builder, onSaved, validator |
| FractionallySizedBox | layout_sizing_positioning | native (alias) | FractionallySizedBox | 0/0 | 4/5 | 0/0 | heightFactor |
| GestureDetector | gestures_focus_drag_drop | native (gesture) | GestureDetector | 0/0 | 2/6 | 2/23 | behavior, excludeFromSemantics, dragStartBehavior, trackpadScrollCausesScale, onTapDown, onTapUp, onTapCancel, onSecondaryTap (+17) |
| GlowingOverscrollIndicator | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| GridPaper | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| GridTile | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| GridTileBar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| GridView | scrolling_lists_grids_slivers | native (alias) | GridView | 0/1 | 5/11 | 0/2 | gridDelegate, itemCount, controller, primary, physics, shrinkWrap, cacheExtent, itemBuilder (+1) |
| Hero | implicit_explicit_animations | native (animation clock) | Hero | 2/2 | 1/5 | 0/0 | createRectTween, flightShuttleBuilder, placeholderBuilder, transitionOnUserGestures |
| HeroControllerScope | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| HeroMode | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| HtmlElementView | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Icon | text_typography_images_visual_effects | native | Icon | 1/1 | 5/11 | 0/0 | fill, weight, grade, opticalSize, semanticLabel, applyTextScaling |
| IconButton | buttons_selection_controls | native | IconButton | 1/1 | 10/20 | 2/4 | visualDensity, splashRadius, focusColor, hoverColor, highlightColor, splashColor, disabledColor, focusNode (+4) |
| IconButtonFilled | buttons_selection_controls | native (alias) | IconButton | 1/1 | 10/20 | 2/4 | visualDensity, splashRadius, focusColor, hoverColor, highlightColor, splashColor, disabledColor, focusNode (+4) |
| IconButtonFilledTonal | buttons_selection_controls | native (alias) | IconButton | 1/1 | 10/20 | 2/4 | visualDensity, splashRadius, focusColor, hoverColor, highlightColor, splashColor, disabledColor, focusNode (+4) |
| IconButtonOutlined | buttons_selection_controls | native (alias) | IconButton | 1/1 | 10/20 | 2/4 | visualDensity, splashRadius, focusColor, hoverColor, highlightColor, splashColor, disabledColor, focusNode (+4) |
| IgnoreBaseline | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| Image | text_typography_images_visual_effects | native | Image | 0/1 | 7/16 | 0/3 | image, colorBlendMode, repeat, centerSlice, matchTextDirection, gaplessPlayback, isAntiAlias, filterQuality (+5) |
| ImageFiltered | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| IndexedSemantics | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| IndexedStack | layout_sizing_positioning | native (alias) | IndexedStack | 0/0 | 5/6 | 0/0 | sizing |
| InkResponse | dialogs_sheets_progress_ink | native (alias) | GestureDetector | 0/0 | 4/18 | 2/10 | focusColor, hoverColor, highlightColor, overlayColor, splashColor, splashFactory, customBorder, enableFeedback (+14) |
| InkWell | dialogs_sheets_progress_ink | native (alias) | GestureDetector | 0/0 | 4/18 | 2/10 | focusColor, hoverColor, highlightColor, overlayColor, splashColor, splashFactory, customBorder, enableFeedback (+14) |
| InputChip | cards_lists_chips_data_display | native (alias) | Chip | 1/1 | 11/26 | 2/3 | labelStyle, deleteIconColor, deleteButtonTooltipMessage, focusNode, autofocus, disabledColor, selectedColor, visualDensity (+8) |
| InputDecorator | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| KeepAlive | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| KeyboardListener | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| KeyedSubtree | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| LayoutId | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| LicensePage | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| LimitedBox | layout_sizing_positioning | native (alias) | Column | 0/0 | 4/4 | 0/0 | - |
| LinearProgressIndicator | dialogs_sheets_progress_ink | native | LinearProgressIndicator | 0/0 | 7/9 | 0/0 | valueColor, semanticsValue |
| ListBody | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| ListTile | cards_lists_chips_data_display | native | ListTile | 0/0 | 11/31 | 2/3 | isThreeLine, dense, visualDensity, selectedColor, textColor, titleTextStyle, subtitleTextStyle, leadingAndTrailingTextStyle (+13) |
| ListView | scrolling_lists_grids_slivers | native | ListView | 0/0 | 6/15 | 0/2 | itemCount, controller, primary, physics, shrinkWrap, prototypeItem, cacheExtent, semanticChildCount (+3) |
| ListWheelScrollView | scrolling_lists_grids_slivers | native (alias) | ListView | 2/2 | 1/10 | 0/1 | controller, physics, diameterRatio, perspective, offAxisFraction, useMagnifier, magnification, overAndUnderCenterOpacity (+2) |
| Localizations | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| LongPressDraggable | gestures_focus_drag_drop | native (gesture) | LongPressDraggable | 2/2 | 2/8 | 0/5 | axis, childWhenDragging, feedbackOffset, dragAnchorStrategy, maxSimultaneousDrags, hitTestBehavior, onDragStarted, onDragUpdate (+3) |
| LookupBoundary | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Magnifier | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| MaterialBanner | dialogs_sheets_progress_ink | native (alias) | Card | 2/2 | 6/14 | 0/1 | contentTextStyle, surfaceTintColor, shadowColor, leadingPadding, forceActionsBelow, overflowAlignment, animation, dividerColor (+1) |
| MaterialUiCompatibilityBridge | new_notable_in_flutter_3_47 | native (alias) | Column | 1/1 | 1/1 | 0/0 | - |
| MatrixTransition | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| MediaQuery | layout_sizing_positioning | native (alias) | Column | 2/2 | 1/1 | 0/0 | - |
| MenuAcceleratorCallbackBinding | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| MenuBar | material | native (alias) | Row | 0/0 | 1/1 | 0/0 | - |
| MergeableMaterial | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| MetaData | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| ModalBarrier | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| NavigationBar | app_structure_navigation | native | NavigationBar | 1/1 | 6/11 | 1/1 | shadowColor, surfaceTintColor, indicatorColor, indicatorShape, labelBehavior |
| NavigationDrawer | app_structure_navigation | native (alias) | Drawer | 1/1 | 4/9 | 1/1 | selectedIndex, shadowColor, surfaceTintColor, indicatorColor, indicatorShape |
| NavigationIndicator | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| NavigationRail | app_structure_navigation | native | NavigationRail | 2/2 | 6/13 | 1/1 | extended, groupAlignment, labelType, indicatorColor, indicatorShape, minExtendedWidth, useIndicator |
| NavigatorPopHandler | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| NestedScrollView | scrolling_lists_grids_slivers | mapped (layout only) | ListView | 1/1 | 3/6 | 0/1 | controller, physics, floatHeaderSlivers, headerSliverBuilder |
| Offstage | text_typography_images_visual_effects | native (alias) | Offstage | 1/1 | 3/9 | 0/0 | replacement, maintainState, maintainAnimation, maintainSize, maintainSemantics, maintainInteractivity |
| Opacity | text_typography_images_visual_effects | native (alias) | AnimatedOpacity | 1/1 | 2/3 | 0/0 | alwaysIncludeSemantics |
| OutlinedButton | buttons_selection_controls | native (alias) | Button | 1/1 | 3/6 | 2/4 | focusNode, autofocus, statesController, onHover, onFocusChange |
| OverflowBar | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| OverflowBox | layout_sizing_positioning | native (alias) | Column | 1/1 | 7/8 | 0/0 | constrainedAxis |
| Padding | layout_sizing_positioning | native (alias) | Column | 1/1 | 2/2 | 0/0 | - |
| PageStorage | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PageView | scrolling_lists_grids_slivers | native | PageView | 0/0 | 4/10 | 1/2 | itemCount, controller, physics, pageSnapping, allowImplicitScrolling, padEnds, itemBuilder |
| PaginatedDataTable | cards_lists_chips_data_display | native (alias) | DataTable | 1/2 | 9/18 | 2/3 | source, header, showFirstLastButtons, initialFirstRowIndex, rowsPerPage, availableRowsPerPage, dragStartBehavior, checkboxHorizontalMargin (+3) |
| PerformanceOverlay | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PhysicalModel | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| PhysicalShape | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| Placeholder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PlatformMenuBar | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PlatformSelectableRegionContextMenu | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PlatformViewLink | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PlatformViewSurface | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PopupMenuButton | buttons_selection_controls | native (alias) | MenuAnchor | 0/0 | 11/18 | 1/4 | initialValue, shadowColor, surfaceTintColor, splashRadius, offset, position, useRootNavigator, itemBuilder (+2) |
| PositionedTransition | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PreferredSize | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| PrimaryScrollController | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Radio | buttons_selection_controls | native | Radio | 2/2 | 5/15 | 1/2 | toggleable, activeColor, focusColor, hoverColor, overlayColor, splashRadius, materialTapTargetSize, visualDensity (+3) |
| RadioGroup | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RadioListTile | buttons_selection_controls | native (composed) | RadioListTile | 2/2 | 5/15 | 1/2 | toggleable, activeColor, focusColor, hoverColor, overlayColor, splashRadius, materialTapTargetSize, visualDensity (+3) |
| RangeSlider | buttons_selection_controls | native | RangeSlider | 0/1 | 4/8 | 1/3 | values, labels, activeColor, inactiveColor, overlayColor, onChangeStart, onChangeEnd |
| RawGestureDetector | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RawKeyboardListener | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RawMagnifier | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RawScrollbar | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RelativePositionedTransition | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RenderObjectToWidgetAdapter | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ReorderableDelayedDragStartListener | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ReorderableDragStartListener | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ReorderableListView | cards_lists_chips_data_display | native (alias) | ListView | 1/2 | 5/14 | 0/4 | itemCount, scrollController, primary, physics, shrinkWrap, header, footer, prototypeItem (+6) |
| ReorderableListViewBuilder | cards_lists_chips_data_display | native (alias) | ListView | 1/2 | 5/14 | 0/4 | itemCount, scrollController, primary, physics, shrinkWrap, header, footer, prototypeItem (+6) |
| RepaintBoundary | async_state_navigation_accessibility | mapped (layout only) | Column | 0/0 | 2/2 | 0/0 | - |
| RepeatingAnimationBuilder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RestorationScope | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RichText | text_typography_images_visual_effects | native (alias) | Text | 1/1 | 7/13 | 0/1 | locale, strutStyle, textWidthBasis, textHeightBehavior, selectionRegistrar, selectionColor, tapGestureRecognizer |
| RootRestorationScope | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| RootWidget | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Router | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Row | layout_sizing_positioning | native | Row | 0/0 | 8/9 | 0/0 | textBaseline |
| SafeArea | layout_sizing_positioning | native | SafeArea | 2/2 | 6/7 | 0/0 | maintainBottomViewPadding |
| Scaffold | app_structure_navigation | native | Scaffold | 0/0 | 13/16 | 0/2 | floatingActionButtonAnimator, resizeToAvoidBottomInset, primary, onDrawerChanged, onEndDrawerChanged |
| ScaffoldMessenger | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ScrollConfiguration | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ScrollNotificationObserver | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SearchAnchor | text_inputs_forms | native (alias) | SearchBar | 0/2 | 11/17 | 3/4 | builder, suggestionsBuilder, controller, focusNode, shadowColor, surfaceTintColor, overlayColor, hintStyle (+1) |
| SearchBar | text_inputs_forms | native | SearchBar | 0/2 | 11/17 | 3/4 | builder, suggestionsBuilder, controller, focusNode, shadowColor, surfaceTintColor, overlayColor, hintStyle (+1) |
| SegmentedButton | buttons_selection_controls | native | SegmentedButton | 2/2 | 3/6 | 1/1 | multiSelectionEnabled, emptySelectionAllowed, showSelectedIcon |
| SelectionArea | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SelectionContainer | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SelectionRegistrarScope | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SemanticsDebugger | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SensitiveContent | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SharedAppData | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ShortcutRegistrar | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ShrinkWrappingViewport | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SimpleDialog | dialogs_sheets_progress_ink | native (alias) | AlertDialog | 0/0 | 11/15 | 0/0 | titleTextStyle, shadowColor, surfaceTintColor, semanticLabel |
| SingleChildScrollView | scrolling_lists_grids_slivers | mapped (layout only) | ListView | 0/0 | 6/11 | 0/0 | primary, physics, controller, dragStartBehavior, keyboardDismissBehavior |
| SizeChangedLayoutNotifier | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SizeTransition | implicit_explicit_animations | native (alias) | AnimatedSize | 2/5 | 4/7 | 0/0 | turns, position, sizeFactor, axis, axisAlignment, filterQuality |
| SizedBox | layout_sizing_positioning | native (alias) | Column | 0/0 | 4/4 | 0/0 | - |
| SizedOverflowBox | layout_sizing_positioning | native (alias) | Column | 1/1 | 7/8 | 0/0 | constrainedAxis |
| Slider | buttons_selection_controls | native | Slider | 1/1 | 5/14 | 1/3 | secondaryTrackValue, activeColor, inactiveColor, secondaryActiveColor, thumbColor, overlayColor, focusNode, autofocus (+3) |
| SliverAnimatedOpacity | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SliverAppBar | app_structure_navigation | native (alias) | AppBar | 0/0 | 7/13 | 0/1 | flexibleSpace, expandedHeight, floating, pinned, snap, stretch, onStretchTrigger |
| SliverConstrainedCrossAxis | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SliverCrossAxisExpanded | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SliverCrossAxisGroup | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverFadeTransition | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverGrid | scrolling_lists_grids_slivers | native (alias) | GridView | 0/2 | 1/1 | 0/0 | delegate, gridDelegate |
| SliverIgnorePointer | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverLayoutBuilder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SliverMainAxisGroup | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverOffstage | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverOpacity | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverOverlapAbsorber | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverOverlapInjector | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverPadding | scrolling_lists_grids_slivers | mapped (layout only) | Column | 1/1 | 2/2 | 0/0 | - |
| SliverSafeArea | layout_sizing_positioning | native (alias) | Column | 2/2 | 6/7 | 0/0 | maintainBottomViewPadding |
| SliverToBoxAdapter | scrolling_lists_grids_slivers | mapped (layout only) | Column | 0/0 | 2/2 | 0/0 | - |
| SliverVisibility | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| SnackBar | dialogs_sheets_progress_ink | native | SnackBar | 1/1 | 10/17 | 0/1 | hitTestBehavior, behavior, actionOverflowThreshold, showCloseIcon, closeIconColor, animation, dismissDirection, onVisible |
| SnapshotWidget | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| SpellCheckSuggestionsToolbar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| StatefulBuilder | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Stepper | cards_lists_chips_data_display | native | Stepper | 1/1 | 4/10 | 1/4 | controller, physics, type, connectorColor, connectorThickness, stepIconBuilder, onStepContinue, onStepCancel (+1) |
| StretchingOverscrollIndicator | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Switch | buttons_selection_controls | native | Switch | 1/1 | 4/19 | 1/4 | activeColor, activeTrackColor, inactiveThumbColor, inactiveTrackColor, activeThumbImage, inactiveThumbImage, thumbColor, trackColor (+10) |
| SwitchListTile | buttons_selection_controls | native (composed) | SwitchListTile | 1/1 | 4/19 | 1/4 | activeColor, activeTrackColor, inactiveThumbColor, inactiveTrackColor, activeThumbImage, inactiveThumbImage, thumbColor, trackColor (+10) |
| TabBar | app_structure_navigation | native | TabBar | 1/1 | 2/16 | 1/1 | controller, isScrollable, indicatorColor, indicatorWeight, indicatorPadding, indicator, indicatorSize, dividerColor (+6) |
| TabBarView | app_structure_navigation | native (alias) | PageView | 1/1 | 2/6 | 0/0 | controller, physics, dragStartBehavior, viewportFraction |
| TabPageSelector | material | native (alias) | Row | 0/0 | 1/1 | 0/0 | - |
| TabPageSelectorIndicator | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TableCell | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TableRowInkWell | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TapRegion | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| TapRegionSurface | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| Text | text_typography_images_visual_effects | native | Text | 1/1 | 9/14 | 0/0 | strutStyle, locale, textWidthBasis, textHeightBehavior, selectionColor |
| TextButton | buttons_selection_controls | native (alias) | Button | 1/1 | 3/6 | 2/4 | focusNode, autofocus, statesController, onHover, onFocusChange |
| TextField | text_inputs_forms | native | TextField | 0/0 | 10/48 | 3/7 | controller, focusNode, undoController, keyboardType, textInputAction, textCapitalization, strutStyle, textAlignVertical (+34) |
| TextFieldTapRegion | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TextFormField | text_inputs_forms | native | TextFormField | 0/0 | 11/51 | 3/8 | controller, focusNode, undoController, keyboardType, textInputAction, textCapitalization, strutStyle, textAlignVertical (+37) |
| TextMagnifier | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TextSelectionGestureDetector | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TextSelectionToolbar | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TextSelectionToolbarTextButton | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Texture | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TickerMode | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Title | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TooltipVisibility | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Transform | text_typography_images_visual_effects | native (alias) | Transform | 0/1 | 3/6 | 0/0 | transform, origin, transformHitTests, filterQuality |
| TreeSliver | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| TweenAnimationBuilder | implicit_explicit_animations | native (animation clock) | TweenAnimationBuilder | 1/2 | 3/3 | 0/2 | tween, builder, onEnd |
| TwoDimensionalScrollable | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| UiKitView | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| UnconstrainedBox | layout_sizing_positioning | native (alias) | Column | 1/1 | 7/8 | 0/0 | constrainedAxis |
| UndoHistory | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| UnmanagedRestorationScope | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| UserAccountsDrawerHeader | material | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| VerticalDivider | cards_lists_chips_data_display | native (alias) | Divider | 0/0 | 4/7 | 0/0 | thickness, indent, endIndent |
| View | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ViewAnchor | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| ViewCollection | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Viewport | widgets | native (alias) | Column | 0/0 | 2/2 | 0/0 | - |
| Visibility | text_typography_images_visual_effects | native (alias) | Visibility | 1/1 | 3/9 | 0/0 | replacement, maintainState, maintainAnimation, maintainSize, maintainSemantics, maintainInteractivity |
| WidgetInspector | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| WidgetToRenderBoxAdapter | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| WidgetsApp | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| WillPopScope | widgets | native (alias) | Column | 0/0 | 1/1 | 0/0 | - |
| Wrap | layout_sizing_positioning | native | Wrap | 0/0 | 9/11 | 0/0 | runAlignment, runSpacing |

## Not implemented (66)

| Widget | Category | Ledger status | Native kind | Required | Optional | Events | Missing (first 8) |
|---|---|---|---|---|---|---|---|
| AnimatedBuilder | async_state_navigation_accessibility | mapped (layout only) | Column | 0/1 | 2/2 | 0/1 | listenable, builder |
| AnimatedCrossFade | implicit_explicit_animations | native (alias) | Column | 3/4 | 3/8 | 0/0 | crossFadeState, firstCurve, secondCurve, sizeCurve, layoutBuilder, excludeBottomFocus |
| AnimatedPadding | implicit_explicit_animations | mapped (layout only) | Column | 2/2 | 3/3 | 0/1 | onEnd |
| BackdropFilter | text_typography_images_visual_effects | native (alias) | Column | 0/1 | 2/3 | 0/0 | filter, blendMode |
| Baseline | layout_sizing_positioning | native (alias) | Column | 0/2 | 2/2 | 0/0 | baseline, baselineType |
| BottomAppBar | app_structure_navigation | native (alias) | Row | 0/0 | 8/11 | 0/0 | notchMargin, surfaceTintColor, shadowColor |
| CallbackShortcuts | gestures_focus_drag_drop | mapped (layout only) | Column | 2/4 | 1/3 | 0/0 | shortcuts, bindings, dispatcher, debugLabel |
| ColorFiltered | text_typography_images_visual_effects | native (alias) | Column | 0/1 | 2/2 | 0/0 | colorFilter |
| CupertinoApp | cupertino | mapped (Material styling) | Column | 0/0 | 3/14 | 0/5 | navigatorKey, home, theme, routes, initialRoute, observers, locale, localizationsDelegates (+8) |
| CupertinoListSection | cupertino | mapped (Material styling) | Column | 0/0 | 6/13 | 0/0 | header, footer, dividerMargin, additionalDividerMargin, topMargin, hasLeading, separatorColor |
| CupertinoListSectionInsetGrouped | cupertino | mapped (Material styling) | Column | 0/0 | 6/13 | 0/0 | header, footer, dividerMargin, additionalDividerMargin, topMargin, hasLeading, separatorColor |
| CupertinoPicker | cupertino | mapped (Material styling) | Column | 2/2 | 2/10 | 0/1 | diameterRatio, offAxisFraction, useMagnifier, magnification, scrollController, squeeze, selectionOverlay, looping (+1) |
| CupertinoScrollbar | cupertino | mapped (Material styling) | Column | 1/1 | 2/8 | 0/1 | controller, thumbVisibility, thickness, thicknessWhileDragging, radiusWhileDragging, scrollbarOrientation, notificationPredicate |
| CupertinoSliverRefreshControl | cupertino | mapped (Material styling) | Column | 0/0 | 1/4 | 0/1 | refreshTriggerPullDistance, refreshIndicatorExtent, builder, onRefresh |
| CupertinoTabScaffold | cupertino | mapped (Material styling) | Column | 0/1 | 2/5 | 0/1 | tabBar, controller, resizeToAvoidBottomInset, restorationId, tabBuilder |
| CustomMultiChildLayout | layout_sizing_positioning | native (alias) | Column | 0/1 | 3/3 | 0/0 | delegate |
| CustomPaint | text_typography_images_visual_effects | native (alias) | Column | 0/0 | 3/7 | 0/0 | painter, foregroundPainter, isComplex, willChange |
| CustomSingleChildLayout | layout_sizing_positioning | native (alias) | Column | 0/1 | 3/3 | 0/0 | delegate |
| DecoratedBox | text_typography_images_visual_effects | native (alias) | Column | 1/1 | 2/3 | 0/0 | position |
| ExcludeSemantics | async_state_navigation_accessibility | mapped (layout only) | Column | 0/0 | 8/16 | 2/8 | button, header, toggled, obscured, readOnly, focusable, focused, excluding (+6) |
| ExpansionPanelList | cards_lists_chips_data_display | native (alias) | Column | 0/0 | 4/7 | 0/1 | expandedHeaderPadding, dividerColor, materialGapSize, expansionCallback |
| FlViewRenderer | new_notable_in_flutter_3_47 | native (alias) | Column | 0/1 | 1/1 | 0/0 | viewId |
| Flow | layout_sizing_positioning | native (alias) | Column | 0/1 | 3/3 | 0/0 | delegate |
| Focus | gestures_focus_drag_drop | mapped (layout only) | Column | 0/0 | 2/11 | 0/2 | focusNode, parentNode, autofocus, canRequestFocus, skipTraversal, descendantsAreFocusable, descendantsAreTraversable, includeSemantics (+3) |
| FocusScope | gestures_focus_drag_drop | native (alias) | Column | 0/0 | 2/11 | 0/2 | focusNode, parentNode, autofocus, canRequestFocus, skipTraversal, descendantsAreFocusable, descendantsAreTraversable, includeSemantics (+3) |
| FocusTraversalGroup | gestures_focus_drag_drop | mapped (layout only) | Column | 1/2 | 1/4 | 0/0 | order, policy, descendantsAreFocusable, descendantsAreTraversable |
| FocusTraversalOrder | gestures_focus_drag_drop | mapped (layout only) | Column | 1/2 | 1/4 | 0/0 | order, policy, descendantsAreFocusable, descendantsAreTraversable |
| Form | text_inputs_forms | native (alias) | Column | 1/1 | 1/3 | 1/2 | canPop, autovalidateMode, onPopInvokedWithResult |
| FutureBuilder | async_state_navigation_accessibility | mapped (layout only) | Column | 0/0 | 1/3 | 0/1 | future, initialData, builder |
| ImageFilter | text_typography_images_visual_effects | native (alias) | Column | 0/1 | 2/3 | 0/0 | filter, blendMode |
| InteractiveViewer | scrolling_lists_grids_slivers | native (alias) | Column | 1/1 | 2/10 | 0/3 | panAxis, boundaryMargin, constrained, maxScale, minScale, panEnabled, scaleEnabled, transformationController (+3) |
| IntrinsicHeight | layout_sizing_positioning | native (alias) | Column | 0/0 | 2/4 | 0/0 | stepWidth, stepHeight |
| IntrinsicWidth | layout_sizing_positioning | native (alias) | Column | 0/0 | 2/4 | 0/0 | stepWidth, stepHeight |
| LayoutBuilder | layout_sizing_positioning | native (alias) | Column | 0/0 | 1/1 | 0/1 | builder |
| ListenableBuilder | async_state_navigation_accessibility | mapped (layout only) | Column | 0/1 | 2/2 | 0/1 | listenable, builder |
| Listener | gestures_focus_drag_drop | mapped (layout only) | Column | 0/0 | 2/3 | 0/9 | behavior, onPointerDown, onPointerMove, onPointerUp, onPointerHover, onPointerCancel, onPointerPanZoomStart, onPointerPanZoomUpdate (+2) |
| Material | dialogs_sheets_progress_ink | native (alias) | Column | 0/0 | 9/13 | 0/0 | type, shadowColor, surfaceTintColor, borderOnForeground |
| MaterialApp | app_structure_navigation | native (alias) | Column | 0/0 | 3/18 | 0/6 | navigatorKey, home, routes, initialRoute, observers, theme, darkTheme, highContrastTheme (+13) |
| MergeSemantics | async_state_navigation_accessibility | mapped (layout only) | Column | 0/0 | 8/16 | 2/8 | button, header, toggled, obscured, readOnly, focusable, focused, excluding (+6) |
| MouseRegion | gestures_focus_drag_drop | mapped (layout only) | Column | 0/0 | 2/5 | 0/3 | cursor, opaque, hitTestBehavior, onEnter, onExit, onHover |
| Navigator | async_state_navigation_accessibility | native (alias) | Column | 0/0 | 1/7 | 0/4 | pages, initialRoute, observers, requestFocus, restorationScopeId, routeDirectional, onGenerateRoute, onGenerateInitialRoutes (+2) |
| NotificationListener | scrolling_lists_grids_slivers | mapped (layout only) | Column | 1/1 | 1/1 | 0/1 | onNotification |
| OrientationBuilder | layout_sizing_positioning | native (alias) | Column | 0/0 | 1/1 | 0/1 | builder |
| Overlay | async_state_navigation_accessibility | mapped (layout only) | Column | 0/1 | 3/4 | 0/1 | controller, initialEntries, overlayChildBuilder |
| OverlayPortal | async_state_navigation_accessibility | mapped (layout only) | Column | 0/1 | 3/4 | 0/1 | controller, initialEntries, overlayChildBuilder |
| PopScope | async_state_navigation_accessibility | native (alias) | Column | 1/1 | 1/2 | 0/1 | canPop, onPopInvokedWithResult |
| Preview | new_notable_in_flutter_3_47 | native (alias) | Column | 0/0 | 3/7 | 0/0 | name, theme, wrapper, brightness |
| RefreshIndicator | dialogs_sheets_progress_ink | native (alias) | Column | 1/1 | 5/9 | 0/2 | displacement, edgeOffset, semanticsValue, triggerMode, onRefresh, notificationPredicate |
| RefreshIndicatorAdaptive | dialogs_sheets_progress_ink | native (alias) | Column | 1/1 | 5/9 | 0/2 | displacement, edgeOffset, semanticsValue, triggerMode, onRefresh, notificationPredicate |
| RotationTransition | implicit_explicit_animations | native (alias) | Column | 2/5 | 4/7 | 0/0 | turns, position, sizeFactor, axis, axisAlignment, filterQuality |
| ScaleTransition | implicit_explicit_animations | native (alias) | Column | 2/5 | 4/7 | 0/0 | turns, position, sizeFactor, axis, axisAlignment, filterQuality |
| Scrollbar | scrolling_lists_grids_slivers | mapped (layout only) | Column | 1/1 | 2/8 | 0/1 | controller, thumbVisibility, trackVisibility, thickness, interactive, scrollbarOrientation, notificationPredicate |
| SelectableRegion | new_notable_in_flutter_3_47 | native (alias) | Column | 1/3 | 1/3 | 0/1 | focusNode, selectionControls, contextMenuBuilder, magnifierConfiguration, onSelectionChanged |
| Semantics | async_state_navigation_accessibility | mapped (layout only) | Column | 0/0 | 8/16 | 2/8 | button, header, toggled, obscured, readOnly, focusable, focused, excluding (+6) |
| ShaderMask | text_typography_images_visual_effects | native (alias) | Column | 0/0 | 2/3 | 0/1 | blendMode, shaderCallback |
| Shortcuts | gestures_focus_drag_drop | mapped (layout only) | Column | 2/4 | 1/3 | 0/0 | shortcuts, bindings, dispatcher, debugLabel |
| SlideTransition | implicit_explicit_animations | native (alias) | Column | 2/5 | 4/7 | 0/0 | turns, position, sizeFactor, axis, axisAlignment, filterQuality |
| SliverFillRemaining | scrolling_lists_grids_slivers | mapped (layout only) | Column | 0/1 | 2/5 | 0/0 | delegate, hasScrollBody, fillOverscroll, viewportFraction |
| SliverFillViewport | scrolling_lists_grids_slivers | mapped (layout only) | Column | 0/1 | 2/5 | 0/0 | delegate, hasScrollBody, fillOverscroll, viewportFraction |
| SliverFixedExtentList | scrolling_lists_grids_slivers | mapped (layout only) | Column | 1/3 | 1/1 | 0/0 | delegate, prototypeItem |
| SliverList | scrolling_lists_grids_slivers | mapped (layout only) | Column | 1/3 | 1/1 | 0/0 | delegate, prototypeItem |
| SliverPersistentHeader | scrolling_lists_grids_slivers | mapped (layout only) | Column | 0/1 | 1/3 | 0/0 | delegate, pinned, floating |
| SliverPrototypeExtentList | scrolling_lists_grids_slivers | mapped (layout only) | Column | 1/3 | 1/1 | 0/0 | delegate, prototypeItem |
| StreamBuilder | async_state_navigation_accessibility | mapped (layout only) | Column | 0/0 | 1/3 | 0/1 | stream, initialData, builder |
| Tooltip | cards_lists_chips_data_display | native (alias) | Column | 0/0 | 11/19 | 0/1 | richMessage, verticalOffset, preferBelow, excludeFromSemantics, exitDuration, enableTapToDismiss, triggerMode, enableFeedback (+1) |
| ValueListenableBuilder | async_state_navigation_accessibility | mapped (layout only) | Column | 0/1 | 2/2 | 0/1 | valueListenable, builder |

