# Section 9: Complete Adaptive AGI UI and Quantum Widget/API Catalog

The following catalog is consolidated from the latest detailed widget specification. Names, file extensions, and syntax labels are normalized to Lumex v11. API signatures are reference contracts; executable examples must follow the normative clean indentation grammar in Sections 1 and 10.

> **Syntax status:** Some catalog samples below retain the historical brace-based UI notation from the v11 widget specification. They are design references, not compilable normative examples; use Sections 1 and 10 for canonical syntax.

## 1. Universal Adaptive, AGI, Fluidity, Color Grading, Motion & Multi-Fold Contract

Every UI widget and element in the Lumex SDK implements a universal adaptive & AGI contract across compact, medium, expanded, single-fold, dual-fold, and triple-fold screens, high-fluidity & high-sensitivity interaction physics, solid/blended/gradient color grading, and spring/shader/shared-element animations.

**Universal Adaptive, AGI,** **Fluidity, Color, Motion & Fold Mixin (All Widgets)**

*Inherited by all 192+ widgets in Lumex SDK.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | widgetId | String | Required | Unique semantic & AGI identifier. Example: widgetId: 'lumex_quantum_panel_01'. |
| Property | adaptiveBreakpoints & foldPostures | BreakpointFoldSpec | Optional | Adapts layout across compact, medium, expanded, single-fold, dual-fold, and triple-fold hinges/angles. Example: { dualFold: { hingeAvoid: true }, tripleFold: { zones: 3 } }. |
| Property | fluidity & sensitivity | FluidSensitivitySpec | Optional | Controls elastic fluidity, damping, velocity scaling, and high-sensitivity touch/pointer/gesture thresholds. Example: { fluidity: 0.92, sensitivity: 'high', velocityScale: 1.2 }. |
| Property | colorGrading & gradientSpec | ColorGradingSpec | Optional | Supports solid colors, exposure/contrast/saturation/LUT grading, and blended/linear/radial/sweep/mesh gradients. Example: { solid: '#0F172A', grading: { contrast: 1.06 }, gradient: 'linear(45deg, #06B6D4, #6366F1, #EC4899)' }. |
| Property | animationSpec | SophisticatedAnimSpec | Optional | Spring physics, curves, staggered/hero/page transitions, and Impeller/GPU shader motion. Example: { curve: 'spring(mass: 0.85, stiffness: 300, damping: 24)', durationMs: 300 }. |
| Property | agiIntent & agiPermissions | AgiMetadata | Optional | Declares semantic role, priority, state introspection, and agent mutation permissions. Example: { intent: 'circuit_optimization', allowAgentMutate: true }. |
| Property | visible / enabled / semanticsLabel | Boolean \| String | Optional | Controls visibility, interactivity, and accessibility/AGI semantics. Example: visible: true, enabled: true, semanticsLabel: 'Control panel'. |
| Event | onInit / onDispose | LifecycleCallback | Optional | Fires when widget mounts or unmounts. Example: onInit: () => mountNode(widgetId) . |
| Event | onFoldOrViewportAdapt | FoldAdaptCallback | Optional | Fires on screen resize, orientation flip, or dual/triple hinge fold angle/posture change. Example: onFoldOrViewportAdapt: (state) => reflowZones(state) . |
| Event | onSensitivityGesture / onAnimationComplete | GestureAnimCallback | Optional | Fires on high-sensitivity pointer/touch/hover velocity or animation completion. Example: onAnimationComplete: (phase) => onAnimDone(phase) . |
| Child / Children | child / children / slots | Widget \| List<Widget> \| Map | Optional | Follows each specific widget's structural slot rules. Example: child: Text('Node'). |

## 2. Layout, Dual/Triple Fold, Slivers, Modifiers & Extended Layout Widgets

**Column / Row / Flex / Wrap / Flow / Stack / IndexedStack / Positioned**

*Core directional, wrapping, custom flow, layered, indexed, and positioned containers with adaptive spacing and fold-aware reflow.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | children / direction / index | List<Widget> \| Axis \| Int | Required (children; direction for Flex) | Child widgets, flex axis, or active IndexedStack index. Example: Column(children: [...], spacing: 12). |
| Property | mainAxisAlignment / crossAxisAlignment / spacing / runSpacing | MainAlg \| CrossAlg \| AdaptiveGap | Optional | Alignment and adaptive spacing/run spacing. Example: mainAxisAlignment: 'spaceBetween', spacing: 10. |
| Property | left / top / right / bottom / width / height / fit | AdaptiveDim \| StackFit | Optional | Adaptive offsets and stack sizing fit. Example: right: 16, bottom: 16. |
| Event | onLayoutBoundsChanged / onWrapTriggered / onIndexChanged | LayoutCallback | Optional | Fires on layout size changes, wrapping, or index switch. Example: onWrapTriggered: (w) => adaptHeader(w) . |
| Child / Children | children | List<Widget> | Required | Ordered or layered child widgets. Example: Stack with gradient background and foreground controls. |

**DualFoldLayout / TripleFoldLayout / FoldZone / HingeSpacer**

*Dedicated containers for dual-fold and triple-fold devices handling multiple physical hinges, crease avoidance, posture transitions, and multi-pane distribution.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | hingeZones / foldPosture / panels / paneWeights | List<HingeRect> \| Posture \| List<Widget> \| List<Double> | Required | Hinge geometries, posture ('flat', 'halfFolded', 'triPane', 'tent', 'book'), pane widgets, and weights. Example: panels: [LeftPane, CenterPane, RightPane], paneWeights: [0.24, 0.48, 0.28]. |
| Property | hingeCreasePadding / syncScrollAcrossHinges / colorGrading | AdaptiveGap \| Bool \| GradingSpec | Optional | Safe padding around hinge creases, synchronized scrolling, and color grading. Example: hingeCreasePadding: 24. |
| Event | onPostureChange / onHingeAngleChange / onCreaseAvoided | FoldCallback | Required | Fires when fold posture or hinge angle changes. Example: onPostureChange: (p) => updateFoldLayout(p) . |
| Child / Children | panels / child | List<Widget> \| Widget | Required | Pane widgets for each fold segment or hinge-aware child. Example: 3-pane quantum IDE on triple-fold. |

**AdaptiveGrid / ResponsiveGrid / GridView /** **SliverGrid / SliverList / CustomScrollView / ScrollView / SingleChildScrollView / ListView**

*Adaptive grids, sliver compositions, and smooth high-FPS scrollable containers.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | children / itemBuilder / slivers | List<Widget> \| Builder | Required | Child widgets, dynamic builder, or sliver list. Example: minTileWidth: 260. |
| Property | columnsByBreakpoint / foldColumns / scrollDirection / physics | ResponsiveIntMap \| Axis \| ScrollPhysics | Optional | Responsive/fold column counts, scroll direction, and fluid/bouncing physics. Example: foldColumns: { dualFold: 2, tripleFold: 3 }. |
| Event | onGridColumnsChanged / onScroll / onScrollEnd / onOverscroll | ScrollGridCallback | Optional | Fires on column count change, scroll, bottom reach, or overscroll. Example: onScrollEnd: () => loadNextBatch() . |
| Child / Children | children / itemBuilder / slivers | List<Widget> | Required | Grid tiles, list items, or slivers. Example: SliverGrid of modules. |

**Container / DecoratedBox / Card / Material / Surface / SafeArea / AdaptiveScaffold / SplitView / MasterDetailPane**

*Styled surfaces, application shells, and master-detail split views supporting solid/blended/gradient colors, color grading, and* *hinge awareness.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | child / body / primaryPane / secondaryPane | Widget | Required (body/panes; optional for Container/Card) | Primary enclosed content or split panes. Example: body: WorkspaceView(). |
| Property | color / gradient / colorGrading / borderRadius / elevation / appBar / navigation | Color \| Gradient \| Grading \| Radius \| Double \| Bar \| Nav | Optional | Solid/gradient/graded surface styling, elevation, app bar, and adaptive navigation. Example: gradient: 'linear(135deg, #1E293B, #0F172A)'. |
| Event | onTap / onHover / onScaffoldAdapt / onPaneSplitChange | SurfaceAdaptCallback | Optional | Pointer interactions and layout/split adaptation callbacks. Example: onPaneSplitChange: (ratio) => saveRatio(ratio) . |
| Child / Children | child, body, panes, chrome slots | Widget \| List<Widget> | Required (body/panes) | Content and optional header/navigation/action slots. Example: SplitView with master tree and detail inspector. |

**Padding / Align / Center / SizedBox / AspectRatio / FractionallySizedBox / ConstrainedBox / IntrinsicHeight / IntrinsicWidth / Expanded / Flexible / Spacer / LayoutBuilder / OrientationBuilder / MediaQuery / Visibility / IgnorePointer / AbsorbPointer**

*Comp**lete layout modifiers plus viewport/orientation/media queries and visibility/pointer-interception wrappers.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | padding / alignment / width / height / aspectRatio / flex / builder / visible / ignoring / absorbing | Insets \| Alg \| Double \| Int \| Builder \| Bool | Required (modifier-specific) | Spacing, alignment, dimensions, aspect ratio, flex factor, layout builder, visibility, or pointer flag. Example: LayoutBuilder(builder: (ctx, constraints) => ...). |
| Property | child | Widget | Required (except Spacer) | Wrapped widget. Example: child: AdaptiveCard(). |
| Event | onConstraintsResolved / onOrientationChange / onVisibilityChanged | ModifierCallback | Optional | Fires when constraints, orientation, or visibility updates. Example: onOrientationChange: (ori) => syncToolbar(ori) . |
| Child / Children | child / builder output | Widget | Required (except Spacer) | Single child widget. Example: Visibility wrapping diagnostic drawer. |

## 3. Typography, Media, Charts, Code, Documents & Display Widgets

**Text / RichText / SelectableText / DefaultTextStyle / RichTextEditor**

*Typography and rich text editing widgets supporting value, fontSize, fontStyle, fontWeight, color, textAlign, maxLines, overfl**ow, gradient shaders, color grading, and formatting.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | value / text / textSpan / initialDoc | String \| InlineSpan \| Doc | Required | Text string, inline spans, or rich document state. Example: value: 'Adaptive Quantum State'. |
| Property | fontSize / fontStyle / fontWeight / color / textAlign / maxLines / overflow | Double \| FontStyle \| FontWeight \| Color \| TextAlign \| Int \| Overflow | Optional | Size, fontStyle ('normal'/'italic'), fontWeight (100–900 / w100–w900), color, alignment, line cap, and overflow. Example: fontSize: 16, fontStyle: 'italic', fontWeight: 'bold', color: '#0F172A'. |
| Property | lineHeight / letterSpacing / fontFamily / gradientShader / colorGrading / textScaler / toolbarConfig | Double \| String \| Shader \| Grading \| Scaler \| Toolbar | Optional | Line height, tracking, font family, gradient shader, color grading, text scaler, and rich editor toolbar. Example: textScaler: 1.05. |
| Event | onTap / onChange / onSelectionChanged / onFormatCommand | TextEditorCallback | Optional | Fires on tap, text edit, selection change, or formatting action. Example: onChange: (htmlOrMd) => syncDoc(htmlOrMd) . |
| Child / Children | children (InlineSpan) / customBlocks | List<InlineSpan \| Widget> | Optional | Inline spans or custom embed blocks. Example: Inline formula spans. |

**Icon / Image / FadeInImage / CircleAvatar / Chip / FilterChip / ChoiceChip / ActionChip / InputChip / Badge / Divider / VerticalDivider / Placeholder**

*Icons, responsive images, avatars, interactive chips, badges, dividers, and placeholders.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | icon / image / label / avatar / count | IconData \| ImageProvider \| String \| Widget \| Int | Required (role-based) | Core display payload per widget. Example: Icon('hub', size: 22). |
| Property | color / backgroundColor / gradient / colorGrading / selected / disabled / fit / thickness | Color \| Gradient \| Grading \| Bool \| BoxFit \| Double | Optional | Colors, gradients, color grading, selection/disabled state, fit, and thickness. Example: selected: true, fit: 'cover'. |
| Event | onPressed / onSelected / onDeleted / onImageLoad / onImageError | DisplayEventCallback | Optional | Fires on press, toggle, delete, or image load/error. Example: onSelected: (s) => toggleTag(s) . |
| Child / Children | child / label / avatar / leading / trailing | Widget | Optional | Child or slot widgets. Example: Badge wrapping an Icon. |

**VideoPlayer /** **AudioPlayer / WaveformView / PdfViewer / CodeEditor / SyntaxHighlighter / DiffViewer / Chart / Sparkline / Gauge**

*Extended multimedia, document, code/IDE, and data-visualization widgets required for full Lumex SDK and AGI IDE workflows.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | source / code / diffLeft / diffRight / series / value / min / max | Uri \| String \| List<Series> \| Double | Required | Media/PDF source, code/diff text, chart series, or gauge/sparkline values. Example: series: [{ label: 'Fidelity', points: [0.91, 0.96, 0.99] }]. |
| Property | language / theme / showLineNumbers / waveformPeaks / autoPlay / chartType / colorGrading | String \| Theme \| Bool \| List<Double> \| Grading | Optional | Syntax language, editor/chart theme, line numbers, audio waveform peaks, playback state, and color grading. Example: language: 'lumex', showLineNumbers: true. |
| Event | onCodeChange / onPlaybackStateChange / onPageChange / onDataPointHover / onGaugeThreshold | ExtendedWidgetCallback | Optional | Fires on code edit, media play/pause/seek, PDF page turn, chart point hover, or gauge alert. Example: onCodeChange: (src) => runLiveTypecheck(src) . |
| Child / Children | controlsOverlay / annotations / customTooltip | Widget | Optional | Optional custom controls, overlays, or tooltips. Example: Custom hover tooltip over chart point. |

## 4. Form, Input, Selection, Picker & Gesture Widgets

**ElevatedButton / FilledButton / FilledButton.tonal / OutlinedButton /** **TextButton / IconButton / SegmentedButton / FloatingActionButton / BackButton / CloseButton**

*Complete action button set with fluid press/hover physics, loading/disabled states, icon/label slots, and color grading.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | onPressed / child / label / icon | Callback? \| Widget | Required (onPressed, child/label) | Press handler and label/icon/child content. Example: FilledButton(label: 'Deploy', onPressed: deployLumexSdk). |
| Property | style / segments / selected / tooltip / fluidity / colorGrading | ButtonStyle \| Segments \| Set \| String \| Fluid \| Grading | Optional | Button style, segments, selection set, tooltip, fluidity, and color grading. Example: segments: ['classical', 'quantum']. |
| Event | onPressed / onLongPress / onSelectionChanged | ButtonCallback | Required (onPressed) | Fires on press, long press, or segment selection. Example: onSelectionChanged: (sel) => setMode(sel) . |
| Child / Children | child / icon / label | Widget | Required | Button content widget(s). Example: Icon + label row. |

**TextField / TextFormField / SearchBar / SearchAnchor / Checkbox / CheckboxListTile / Radio / RadioListTile / RadioGroup / Switch / SwitchListTile / Slider / RangeSlider / DropdownMenu /** **DropdownButton / Autocomplete / Form / FormField**

*Full form and input controls including DropdownMenu and RadioGroup with validation and adaptive sizing.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | controller / value / initialValue / onChanged | Controller \| T \| Callback<T>? | Required (onChanged/value) | Value/controller binding and change callback. Example: value: shots, onChanged: (v) => setShots(v). |
| Property | decoration / labelText / hintText / errorText / dropdownMenuEntries / options / min / max / divisions | Decoration \| String \| List \| Double \| Int | Optional (Required for DropdownMenu) | Labels, hints, validation errors, menu options, and slider bounds/steps. Example: dropdownMenuEntries: ['ibm_brisbane', 'simulator_aer']. |
| Event | onChanged / onSubmitted / onFieldSubmitted / onSaved / validator | FormInputCallback | Required (onChanged) | Fires on change, submit, form save, or validation. Example: validator: (v) => v.isEmpty ? 'Required' : null . |
| Child / Children | child / leading / trailing / prefix / suffix | Widget | Optional | Adornments and form container child. Example: Prefix icon and clear suffix button. |

**OtpInput / RatingBar / ColorPicker / FilePicker / DropZone / SignaturePad / DatePicker /** **TimePicker / DateRangePicker**

*Specialized enterprise & creative input widgets for OTP/PIN codes, ratings, color/gradient picking, drag-and-drop file selection, digital signatures, and dates/times.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | length / value / color / gradientStops / acceptedTypes / strokes / selectedDate | Int \| Any \| Color \| List \| Path \| DateTime | Required (role-based) | OTP digit count, rating/color/file/signature/date value. Example: length: 6 for OtpInput or acceptedTypes: ['.lumex', '.qasm', '.json'] for DropZone. |
| Property | allowHalf / showAlpha / multiple / penColor / strokeWidth / minDate / maxDate | Bool \| Color \| Double \| DateTime | Optional | Half-stars, alpha channel, multi-file, ink color/width, and date bounds. Example: allowHalf: true. |
| Event | onCompleted / onChange / onFilesDropped / onSignatureEnd / onDateSelected | SpecializedInputCallback | Required (primary input event) | Fires on completion, value change, file drop, stroke end, or date selection. Example: onFilesDropped: (files) => importProjectFiles(files) . |
| Child / Children | dropPlaceholder / triggerWidget | Widget | Optional | Custom drop-zone prompt or picker trigger. Example: DropZone displaying upload icon and supported file chips. |

**GestureDetector / InkWell / InkResponse / Focus / FocusScope / Actions / Shortcuts / Dismissible / Draggable / LongPressDraggable / DragTarget / InteractiveViewer / ReorderableListView / PopupMenuButton**

*High-sensitivity* *touch/pointer gestures, keyboard shortcuts, drag-and-drop, swipe dismiss, zoom/pan, reorderable lists, and context/popup menus.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | child / data / builder / itemBuilder / itemCount / itemBuilderPopup | Widget \| Object \| Builder \| Int | Required | Target widget, drag data, item builder, or menu items. Example: ReorderableListView(itemCount: gates.length, onReorder: reorderGates, itemBuilder: ...). |
| Property | behavior / scaleEnabled / panEnabled / minScale / maxScale / direction | HitTestBehavior \| Bool \| Double \| Axis | Optional | Hit sensitivity, zoom/pan bounds, and dismiss/reorder axis. Example: minScale: 0.25, maxScale: 8.0. |
| Event | onTap / onPanUpdate / onScaleUpdate / onAccept / onDismissed / onReorder / onSelected | InteractionCallback | Optional (Required for ReorderableListView) | High-sensitivity gesture, drop, dismiss, reorder, and menu selection callbacks. Example: onReorder: (oldIdx, newIdx) => swapCircuitSteps(oldIdx, newIdx) . |
| Child / Children | child / itemBuilder output | Widget \| List<Widget> | Required | Interactive or reorderable child widget(s). Example: Draggable circuit gate block. |

## 5. Animation, Fluidity, Color Grading, Shaders & Sophisticated Motion Widgets

**AnimatedContainer / AnimatedOpacity / AnimatedPadding / AnimatedAlign / AnimatedPositioned / AnimatedSwitcher / AnimatedCrossFade / AnimatedSize / AnimatedPhysicalModel / AnimatedDefaultTextStyle / AnimatedList / AnimatedGrid**

*I**mplicit and collection animation widgets for fluid transitions, cross-fades, size morphing, and animated lists/grids.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | duration / curve / child | Duration \| Curve \| Widget | Required | Animation duration, spring/easing curve, and child widget. Example: duration: Duration(milliseconds: 280), curve: Curves.fastOutSlowIn. |
| Property | opacity / padding / alignment / color / decoration / firstChild / secondChild | Double \| Insets \| Alg \| Color \| Dec \| Widget | Required (per variant) | Animated target property or cross-fade children. Example: firstChild: CompactView(), secondChild: ExpandedView(). |
| Event | onEnd | VoidCallback? | Optional | Fires when animation completes. Example: onEnd: () => markTransitionReady() . |
| Child / Children | child / firstChild / secondChild | Widget | Required | Animated child widget(s). Example: AnimatedSwitcher transitioning between loading and result. |

**Hero / PageRouteBuilder /** **SlideTransition / ScaleTransition / FadeTransition / RotationTransition / SizeTransition / DecoratedBoxTransition / CustomPainter / BackdropFilter / ShaderMask / ClipRRect / ClipPath / ColorFiltered**

*Explicit transitions, Hero flights, custom canvas paintin**g, glass blur, fragment/gradient shaders, clipping, and color grading/LUT filtering.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | tag / child / turns / scale / position / opacity / painter / shaderCallback / filter / colorFilter | Object \| Widget \| Animation<T> \| Painter \| ShaderCb \| Filter | Required (per widget) | Hero tag, transition drive, custom painter, shader callback, blur filter, or ColorFilter matrix/LUT. Example: ColorFiltered(colorFilter: ColorFilter.matrix(...), child: PreviewImage). |
| Property | clipper / borderRadius / blendMode | CustomClipper \| BorderRadius \| BlendMode | Optional | Clip shape/radius and color blend mode. Example: blendMode: BlendMode.screen. |
| Event | onTransitionCompleted / onPaintFrame | MotionEventCallback | Optional | Fires on route/hero completion or custom paint frame. Example: onTransitionCompleted: () => focusEditor() . |
| Child / Children | child | Widget | Required | Target widget receiving motion, shader, blur, clip, or color grading. Example: ShaderMask applying a 3-stop gradient over a badge. |

## 6. Navigation, Data Views, Overlays, Feedback, AGI & Quantum Visual Widgets

**AppBar / SliverAppBar / BottomAppBar / NavigationBar / NavigationRail / Drawer / TabBar / TabBarView /** **DefaultTabController / Breadcrumb / Pagination / Stepper / Timeline / CalendarView**

*Bars, adaptive navigation rails/drawers, tabs, breadcrumbs, pagination, multi-step steppers, timelines, and calendars.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | title / destinations / tabs / currentIndex / items / steps / events / selectedDate | Widget \| List \| Int \| DateTime | Required (per widget) | Title, destinations, tabs, index, items, steps, timeline/calendar data. Example: Stepper(currentStep: stepIndex, steps: [...]). |
| Property | leading / actions / pinned / floating / snap / labelBehavior / pageSize | Widget \| List<Widget> \| Bool \| LabelAlg \| Int | Optional | Bar slots, sliver pinning/floating, label mode, and page size. Example: labelBehavior: NavigationRailLabelBehavior.selected. |
| Event | onDestinationSelected / onTap / onPageChanged / onStepContinue / onDateSelected | NavStepCallback | Required (for interactive selection) | Fires on nav, tab, page, step, or calendar selection. Example: onStepContinue: () => advanceWizardStep() . |
| Child / Children | title, leading, actions, children (TabBarView) | Widget \| List<Widget> | Optional (Required for TabBarView) | Bar slots or tab panel views. Example: TabBarView with editor, console, and quantum simulator tabs. |

**DataTable / PaginatedDataTable / TreeView / HierarchicalList / ListTile / ExpansionTile / CarouselView**

*Structured tables, hierarchical tree/folder views, list tiles, accordions, and carousels.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | columns / rows / nodes / title / children | List<DataColumn> \| List<DataRow> \| List<TreeNode> \| Widget \| List<Widget> | Required | Table columns/rows, tree nodes, tile title, or expansion/carousel children. Example: TreeView(nodes: projectFileTree). |
| Property | sortColumnIndex / sortAscending / rowsPerPage / leading / trailing / expanded / flexWeights | Int? \| Bool \| Widget \| List<Int> | Optional | Sorting, pagination, tile slots, accordion expansion, and carousel flex weights. Example: sortColumnIndex: 0, sortAscending: true. |
| Event | onSelectChanged / onSort / onNodeExpand / onTap / onExpansionChanged | DataTreeCallback | Optional | Fires on row selection, column sort, tree expand, tile tap, or accordion toggle. Example: onNodeExpand: (node, isOpen) => loadChildren(node) . |
| Child / Children | leading, trailing, title, subtitle, children | Widget \| List<Widget> | Required (for ExpansionTile/CarouselView) | Row slots or nested child widgets. Example: ExpansionTile with parameter controls inside. |

**AlertDialog / Dialog / SimpleDialog / BottomSheet / showModalBottomSheet / DraggableScrollableSheet / SnackBar / ScaffoldMessenger / CircularProgressIndicator /** **LinearProgressIndicator / RefreshIndicator / Tooltip**

*Dialogs, adaptive modal/draggable bottom sheets, snackbars, progress & refresh indicators, and tooltips.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | title / content / child / message / value / onRefresh / initialChildSize / minChildSize / maxChildSize | Widget \| String \| Double? \| RefreshCb | Required (per widget) | Overlay content, snackbar text, progress value, refresh callback, or draggable sheet sizes. Example: DraggableScrollableSheet(initialChildSize: 0.4, minChildSize: 0.2, maxChildSize: 0.9, builder: ...). |
| Property | actions / showDragHandle / constraints / backgroundColor / elevation / triggerMode | List<Widget> \| Bool \| BoxConstraints \| Color \| Double \| TooltipTrigger | Optional | Dialog actions, drag handle, constraints, color, elevation, and tooltip trigger. Example: showDragHandle: true. |
| Event | onRefresh / onDismissed / onSheetSizeChanged | OverlayCallback | Optional (Required for RefreshIndicator) | Fires on pull-to-refresh, snackbar dismissal, or sheet resize. Example: onDismissed: (reason) => clearToast(reason) . |
| Child / Children | content, actions, child, builder output | Widget \| List<Widget> | Required (content/child/builder) | Overlay body, actions, or wrapped target. Example: AlertDialog with confirmation text and cancel/confirm buttons. |

**QuantumCircuitCanvas / BlochSphereView / ProbabilityHistogram / AgiStreamBubble / AgiActionChip**

*Specialized quantum visualization and AGI agent UI* *widgets for circuit editing, Bloch vectors, shot histograms, streaming LLM/AGI turns, and agent action chips.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | circuit / blochVector / counts / shots / streamChunks / confidence / actionSpec | CircuitModel \| BlochCoords \| Map<String,Int> \| Stream \| Double \| ActionSpec | Required | Quantum circuit, (θ, φ, r) state, measurement counts, AGI stream, or action spec. Example: BlochSphereView(theta: 1.5708, phi: 0.0, radius: 1.0). |
| Property | showNoiseModel / basis / streaming / statusBadge / requireHumanApproval | Bool \| String \| Badge | Optional | Noise overlay, measurement basis, streaming indicator, status badge, and human-in-the-loop approval flag. Example: requireHumanApproval: true. |
| Event | onGateDrop / onQubitSelect / onHistogramBarTap / onStreamToken / onApproveAction | QuantumAgiCallback | Optional | Fires on gate placement, qubit tap, bar click, stream token, or AGI action approval. Example: onGateDrop: (gate, wire, step) => insertGate(gate, wire, step) . |
| Child / Children | toolbar / inspectorSlot / actionButtons | Widget \| List<Widget> | Optional | Optional circuit toolbar, state inspector, or AGI action buttons. Example: AgiStreamBubble with reasoning accordion and 'Apply Patch' button. |

## 7. Quantum Computing UI Functions, Keywords & Keywords (Detailed with Usage Examples)

Dedicated quantum computing UI functions, keywords, and keywords with explicit definitions and usage examples for Lumex (.lumex), UI widgets, and AI coding agents.

**Quantum Computing UI Functions & Concrete Usage Examples**

*Callable quantum functions for registers, gates, measurements, statevectors, density matrices, Bloch coordinates, expectations, and variational circuits.*

| Category | Keyword / Function / Keyword | Meaning / Role | Required / Optional | Usage Example (Lumex / UI / Quantum / Math) |
| --- | --- | --- | --- | --- |
| Quantum Fn | allocateQubits(count, ancillaCount) | Allocates logical & ancilla qubits | Required | allocateQubits(4, ancillaCount: 1) // creates 4 data qubits + 1 ancilla qubit |
| Quantum Fn | resetQubit(qIndex) | Resets target qubit to \|0⟩ | Required | resetQubit(0) // resets qubit 0 back to \|0⟩ state before re-use |
| Quantum Fn | barrier(qubits) | Prevents gate reordering / draws barrier | Optional | barrier([q[0], q[1], q[2]]) // separates state prep from measurement |
| Quantum Fn | applyGate(gate, targets, controls, params) | Applies unitary gate to register | Required | applyGate('RX', targets: [q[0]], controls: [], params: { theta: 1.5708 }) |
| Quantum Fn | entangleBellPair(qA, qB) | Creates Bell state \|Φ⁺⟩ = (\|00⟩+\|11⟩)/√2 | Required | entangleBellPair(q[0], q[1]) // applies H on q[0] then CX(q[0], q[1]) |
| Quantum Fn | qft(qubits) | Applies Quantum Fourier Transform | Optional | qft([q[0], q[1], q[2]]) // transforms computational basis to phase basis |
| Quantum Fn | measureBasis(qubits, basis, shots) | Measures in Z/X/Y/Bell basis over N shots | Required | measureBasis([q[0], q[1]], basis: 'Z', shots: 2048) // returns {'00': 1020, '11': 1028} |
| Quantum Fn | midCircuitMeasure(qubit, cbit) | Reads out qubit mid-circuit into cbit | Optional | midCircuitMeasure(q[2], cbit: c[0]) // conditional branch on c[0] == 1 |
| Quantum Fn | computeStatevector() | Returns complex amplitude vector \|ψ⟩ | Optional | let sv = computeStatevector() // e.g. [0.7071+0i, 0, 0, 0.7071+0i] |
| Quantum Fn | computeDensityMatrix() | Returns density operator ρ = ∑ p_k \|ψ_k⟩⟨ψ_k\| | Optional | let rho = computeDensityMatrix() // used for mixed/noisy states |
| Quantum Fn | blochCoords(qubit) | Returns Bloch sphere (theta, phi, radius) | Optional | let b = blochCoords(q[0]) // theta: pi/2, phi: 0.0, radius: 1.0 for \|+⟩ |
| Quantum Fn | fidelity(rhoA, rhoB) / purity(rho) | Computes fidelity F(ρ,σ) or purity Tr(ρ²) | Optional | let f = fidelity(rho_target, rho_actual) // returns 0.0..1.0; purity(rho) == 1.0 if pure |
| Quantum Fn | vonNeumannEntropy(rho) | Computes S(ρ) = -Tr(ρ log₂ ρ) | Optional | let s = vonNeumannEntropy(rho_0) // 0.0 for pure state, 1.0 for maximally mixed |
| Quantum Fn | expectationValue(hamiltonian) | Evaluates ⟨ψ\|H\|ψ⟩ expectation value | Optional | expectationValue('0.5 * Z0 * Z1 - 0.8 * X0') // returns energy float |
| Quantum Fn | runVqe(ansatz, hamiltonian, optimizer) | Runs Variational Quantum Eigensolver loop | Optional | runVqe(ansatz: 'hardware_efficient', hamiltonian: h2_mol, optimizer: 'COBYLA') |
| Quantum Fn | runQaoa(costGraph, layers) | Runs QAOA combinatorial optimization | Optional | runQaoa(costGraph: maxcut_graph, layers: 3) // optimizes angle parameters (γ, β) |

**Quantum Computing Keywords &** **Keywords with Usage Examples**

*Dirac notation, basis states, quantum gates, tensor/adjoint* *operators, observables, and hardware noise parameters.*

| Category | Keyword / Function / Keyword | Meaning / Role | Required / Optional | Usage Example (Lumex / UI / Quantum / Math) |
| --- | --- | --- | --- | --- |
| State / Dirac | \|ψ⟩, \|φ⟩, \|0⟩, \|1⟩ | Ket vectors & computational basis states | Required | state_label = '\|ψ⟩ = α\|0⟩ + β\|1⟩' // superposition state ket |
| State / Dirac | \|+⟩, \|−⟩, \|i⟩, \|+i⟩, \|−i⟩ | Hadamard & phase eigenstates | Required | plus_state = '\|+⟩ = (\|0⟩ + \|1⟩) / √2' // +1 eigenstate of Pauli-X |
| State / Dirac | \|Φ⁺⟩, \|Φ⁻⟩, \|Ψ⁺⟩, \|Ψ⁻⟩, \|GHZ⟩, \|W⟩ | Entangled Bell, GHZ & W states | Required | bell_phi_plus = '\|Φ⁺⟩ = (\|00⟩ + \|11⟩) / √2' // maximal 2-qubit entanglement |
| State / Dirac | ⟨ψ\|, ⟨φ\|ψ⟩, \|ψ⟩⟨φ\| | Bra vector, inner product & outer product | Required | inner = '⟨φ\|ψ⟩' // overlap amplitude; projector = '\|0⟩⟨0\|' |
| Gate / Op | H, X, Y, Z, S, T, CX/CNOT, CZ, SWAP, CCX | Standard single & multi-qubit gates | Required | cx_gate = 'CX(q[0] ↦ q[1])' // flips q[1] when q[0] is \|1⟩ |
| Gate / Op | RX(θ), RY(θ), RZ(θ), P(λ), U(θ,φ,λ) | Parameterized rotation & unitary gates | Required | rot_y = 'RY(π/4) \|0⟩' // rotates Bloch vector by 45 degrees around Y |
| Gate / Op | † (Dagger), ⊗ (Tensor), ⊕ (XOR), ↦ (Maps to) | Adjoint/conjugate transpose & tensor ops | Required | adjoint_rule = '(U†) = (U*)ᵀ' ; tensor_rule = '\|0⟩ ⊗ \|1⟩ = \|01⟩' |
| Observable / QPU | ⟨Z⟩, ⟨X⟩, ⟨Y⟩, ρ, ℋ, F(ρ,σ), S(ρ), T₁, T₂ | Expectations, density matrix, Hamiltonian & noise | Optional | obs = '⟨ψ\|ℋ\|ψ⟩' ; decoherence = 'T₁ = 120µs, T₂ = 85µs' |

## 8. Comprehensive Keyword Catalog (677 Unicode Glyph and UI Palette Entries)

The 677 entries in this section are Unicode glyph, math-symbol, and UI-palette keywords for the editor and widget catalog. They are separate from the 1,200 standard-library built-ins numbered 001-600 in Section 5 and 601-1200 in Section 7. Every glyph group includes the full list, count, and explicit usage examples so nothing is left vague.

**Complete Unicode Glyph and UI Palette Catalog (677 Entries Included)**

*Full 677-entry glyph/palette catalog with explicit meaning and usage examples per group.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Keyword Group | 1. Basic Arithmetic, Relational & Equivalence (70) | Arithmetic, equality, approximation, congruence & inequality | Required (SDK & Editor) | Keywords: + − × ÷ ± ∓ ∗ ∙ ⋅ ÷⁄ √ ∛ ∜ ! !! % ‰ ‱ = ≠ ≈ ≃ ≅ ≡ ≢ ∼ ∽ ≂ ≄ ≆ ≇ ≉ ≊ ≋ ≌ ≍ ≎ ≏ ≐ ≑ ≒ ≓ ≔ ≕ ≖ ≗ ≘ ≙ ≚ ≛ ≜ ≝ ≞ ≟ < > ≤ ≥ ≦ ≧ ≨ ≩ ≪ ≫ ≬ ≭ ≮ ≯ ≰ ≱ \| Usage: x := √(a² + b²); err ≈ 0.001; fidelity ≥ 0.99; state_a ≡ state_b; tol ± 0.05; ratio ‰ / ‱ |
| Keyword Group | 2. Mathematical Logic, Boolean & Inference (45) | Propositional/predicate logic, quantifiers, entailment & truth constants | Required (SDK & Editor) | Keywords: ¬ ~ ∧ ∨ ⊕ ⊻ ⊼ ⊽ → ↔ ⇒ ⇔ ⇐ ⇎ ⇏ ⇍ ∀ ∃ ∄ ∴ ∵ ⊢ ⊣ ⊤ ⊥ ⊨ ⊭ ⊬ ⊮ ⊯ ⋕ ⋖ ⋗ ⋘ ⋙ ⋚ ⋛ ⋜ ⋝ ⋞ ⋟ ⋠ ⋡ ⋢ ⋣ \| Usage: ¬is_locked ∧ (has_qubit ∨ has_ancilla); ∀q ∈ QReg: ∃m: m ⊨ spec; premise ⊢ conclusion; ⊤ / ⊥ |
| Keyword Group | 3. Set Theory, Functions & Combinatorics (52) | Membership, subsets, unions/intersections, products, sums & cardinalities | Required (SDK & Editor) | Keywords: ∈ ∉ ∊ ∋ ∌ ∍ ∅ ∩ ∪ ⊂ ⊃ ⊄ ⊅ ⊆ ⊇ ⊈ ⊉ ⊊ ⊋ ⊌ ⊍ ⊎ ⊓ ⊔ ⨃ ⨄ ⨅ ⨆ ∏ ∐ ∑ −+ ±× ∘ ∣ ∤ ∥ ∦ ∧ ∨ ⋂ ⋃ Ⱶ ⱶ ⅀ ℶ ℷ ℸ ℵ ℶ ℷ ℸ \| Usage: q ∈ active_qubits; empty_set = ∅; (A ∩ B) ⊆ (A ∪ B); ∑_{k=0}^{n} p_k = 1; ∏_{i} λ_i; (f ∘ g)(x) |
| Keyword Group | 4. Calculus, Analysis, Linear Algebra & Quantum/Dirac (70) | Derivatives, integrals, norms, brackets, Dirac states/operators & number sets | Required (SDK & Editor) | Keywords: ∂ ∇ ∆ ∫ ∬ ∭ ∮ ∯ ∰ ∱ ∲ ∳ ∞ ∝ ∠ ∡ ∢ ∟ ⊥ ⋫ ⋬ ⋭ \| ‖ ⟨ ⟩ 〈 〉 ⌈ ⌉ ⌊ ⌋ ⟦ ⟧ ⦇ ⦈ \|ψ⟩ \|φ⟩ \|χ⟩ \|0⟩ \|1⟩ \|+⟩ \|−⟩ \|i⟩ ⟨ψ\| ⟨φ\| ⟨0\| ⟨1\| ⟨φ\|ψ⟩ \|ψ⟩⟨φ\| ⊗ ⊕ † ‡ § ¶ ℧ Ω K ħ ℓ ℘ ℜ ℑ ℙ ℂ ℕ ℚ ℝ ℤ \| Usage: iħ (∂\|ψ⟩/∂t) = ℋ\|ψ⟩; ⟨φ\|ψ⟩; \|ψ⟩⟨ψ\|; H ⊗ I; U†; ‖v‖₂; ⌈shots/2⌉; ⌊angle⌋; ψ ∈ ℂ² |
| Keyword Group | 5. Arrows, Flows, Pipes & Transformations (103) | State transitions, data pipelines, UI navigation cues & undo/redo/loop arrows | Required (SDK & Editor) | Keywords: ← ↑ → ↓ ↔ ↕ ↖ ↗ ↘ ↙ ↚ ↛ ↮ ⇎ ⇏ ⇍ ⇐ ⇑ ⇒ ⇓ ⇔ ⇕ ⇖ ⇗ ⇘ ⇙ ⇚ ⇛ ⇜ ⇝ ⇞ ⇟ ⇠ ⇡ ⇢ ⇣ ⇤ ⇥ ⇦ ⇧ ⇨ ⇩ ⇪ ⇫ ⇬ ⇭ ⇮ ⇯ ⇰ ⇱ ⇲ ⇳ ⇴ ⇵ ⇶ ⇷ ⇸ ⇹ ⇺ ⇻ ⇼ ⇽ ╾ ╼ ⇿ ➔ ➘ ➙ ➚ ➘ ➔ ➢ ➣ ➤ ➥ ➦ ➧ ➨ ➩ ➪ ➫ ➬ ➭ ➮ ➯ ➰ ➿ ⟰ ⟱ ⟲ ⟳ ⟴ ⟵ ⟶ ⟷ ⟸ ⟹ ⟺ ⟻ ⟼ ⟽ ⟾ ⟿ \| Usage: input ⟶ parser ⟶ typechecker ⟶ qpu; \|0⟩ ↦ \|+⟩; undo ⟲ / redo ⟳; fold_left ⇤ / fold_right ⇥ |
| Keyword Group | 6. Geometric Shapes, Blocks, Stars & Box/UI Glyphs (119) | Quantum gate keywords, Bloch/radar markers, status dots, ratings & UI blocks | Required (SDK & Editor) | Keywords: ■ □ ▢ ▣ ▤ ▥ ▦ ▧ ▨ ▩ ▪ ▫ ▬ ▭ ▮ ▯ ▰ ▱ ▲ △ ▴ ▵ ▶ ▷ ▸ ▹ ► ▻ ▼ ▽ ▾ ▾ ◀ ◁ ◂ ◃ ◄ ◅ ◆ ◇ ◈ ◉ ◊ ○ ◌ ◍ ◎ ● ◐ ◑ ◒ ◓ ◔ ◕ ◖ ◗ ◘ ◙ ◚ ◛ ◜ ◝ ◞ ◟ ◠ ◡ ◢ ◣ ◤ ◥ ◦ ◧ ◨ ◩ ◪ ◫ ◬ ◭ ◮ ◯ ★ ☆ ✦ ✧ ✩ ✪ ✫ ✬ ✭ ✮ ✯ ✰ ✱ ✲ ✳ ✴ ✵ ✶ ✷ ✸ ✹ ✺ ✻ ✼ ✽ ✾ ✿ ❀ ❁ ❂ ❃ ❄ ❅ ❆ ❇ ❈ ❉ ❊ ❋ \| Usage: play_icon = ▶; target_xor = ⊕ / ◉; star_rating = ★ ★ ☆; phase_pie = ◕; panel_split = ◧ / ◨ |
| Keyword Group | 7. Greek Alphabet Uppercase & Lowercase (53) | Angles, phases, eigenvalues, tolerances, operators & physics constants | Required (SDK & Editor) | Keywords: Α Β Γ Δ Ε Ζ Η Θ Ι Κ Λ Μ Ν Ξ Ο Π Ρ Σ Τ Υ Φ Χ Ψ Ω α β γ δ ε ζ η θ ι κ λ μ ν ξ ο π ρ ς σ τ υ φ χ ψ ω ϑ ϕ ϖ ϱ \| Usage: θ = π/2, φ = 0.0 (Bloch angles); ΔE = E₁ − E₀; Ω (Rabi frequency); γ, β (QAOA parameters); α, λ |
| Keyword Group | 8. Currency, Units, Legal, Punctuation & Status Marks (97) | Currencies (including ৳), temperature/arc units, legal marks, check/cross & status badges | Required (SDK & Editor) | Keywords: $ ¢ £ ¤ ¥ ₹ ৳ € ₽ ₩ ₪ ₫ ₦ ₱ ₡ ₴ ₸ ₼ ₾ ₿ ° ′ ″ ‴ № ™ © ® ℗ ℠ ℔ ℆ ℈ ℉ ℃ ℩ K Å ℬ ℭ ℰ ℱ ℳ ℞ ℟ ℣ ℥ Ω ℧ ℨ ✓ ✔ ✕ ✖ ✗ ✘ ✚ ✠ ✡ ✢ ✣ ✤ ✥ ✦ ✧ ❀ ❁ ❂ ❃ ❄ ❅ ❆ ❇ ❈ ❉ ❊ ❋ ⚠ ⚡ ⚙ ⚛ ⚜ ⚖ ⚗ ⚘ ⚙ ♾ ⚢ ⚣ ⚤ ⚥ ⚦ ⚧ ⚨ ⚩ ⚪ ⚫ \| Usage: price = '৳1,250' or '$99'; temp = '25.0 ℃' (298.15 K); status = '✓ Passed' / '⚠ Warning'; loop = '♾' |
| Keyword Group | 9. Box-Drawing & Terminal/TUI Border Glyphs (68) | CLI/TUI circuit diagrams, ASCII/Unicode tables, trees & terminal panels | Required (SDK & Editor) | Keywords: ─ ━ │ ┃ ┄ ┅ ┆ ┇ ┈ ┉ ┊ ┋ ┌ ┍ ┎ ┏ ┐ ┑ ┒ ┓ └ ┕ ┖ ┗ ┘ ┙ ┚ ┛ ├ ┝ ┞ ┟ ┠ ┡ ┢ ┣ ┤ ┥ ┦ ┧ ┨ ┩ ┪ ┫ ┬ ┭ ┮ ┯ ┰ ┱ ┲ ┳ ┴ ┵ ┶ ┷ ┸ ┹ ┺ ┻ ┼ ┽ ┾ ┿ ╀ ╁ ╂ ╃ \| Usage: q[0] ──[H]──●──; q[1] ───────⊕──; box = '┏━━━┓<br>┃UI ┃<br>┗━━━┛' |
| Event | onKeywordSelect / onKeywordCopy | Keyword picker & copy event | Optional | onKeywordSelect: (sym) => editor.insertText(sym) // inserts chosen keyword into Lumex code/formula |
| Child / Children | keywordGrid / categoryTabs | Grouped keyword browser UI | Optional | TabBar(tabs: ['Quantum', 'Math', 'Arrows', 'UI']) + AdaptiveGrid(children: keywordChips) |

## 9. Lumex Programming Language Syntax, Keywords, Types & SDK Specification

Complete Lumex (.lumex) programming language syntax, keywords, type system, adaptive/fold/color/motion/quantum blocks, and runnable code examples for AI coding agent SDK updates.

**Lumex Language Keywords, Declarations, Types, Control Flow & Quantum Constructs**

*Core syntactic constructs supported in Lumex (.lumex) source files and Lu**mex SDK AST/IR.*

| Category | Name (Property / Event / Child) | Type / Value | Required / Optional | Description & Usage Example |
| --- | --- | --- | --- | --- |
| Property | Module, Function, State & Type Keywords | Lumex Core Syntax | Required | module, import, export, fn, async, await, return, let, const, mut, state, computed, effect, struct, enum, trait, impl, match, if, else, for, while, break, continue, try, catch, throw. Example: fn bell_state() -> Circuit { ... }. |
| Property | Adaptive, Fold, Color, Motion & AGI Keywords | Lumex UI/AGI Syntax | Required | ui, adaptive, breakpoint, fold2, fold3, posture, fluid, sensitivity, grade, gradient, blend, animate, spring, shader, agi, intent, prompt, agent, tool, guard. Example: adaptive ui CircuitView on fold2, fold3 { ... }. |
| Property | Quantum Computing Keywords & Operators | Lumex Quantum Syntax | Required | quantum, qubit, qreg, creg, gate, measure, basis, shots, unitary, hamiltonian, observable, statevector, density, bloch, fidelity, entropy, vqe, qaoa, qft, bell; operators: \|...⟩, ⟨...\| , †, ⊗, ↦. Example: quantum fn ghz(n: Int) { ... }. |
| Property | Primitive, Collection & Quantum Types | Lumex Type System | Required | Int, Float, Bool, String, Bytes, Void, Any, List<T>, Map<K,V>, Set<T>, Option<T>, Result<T,E>, Stream<T>, Color, Gradient, Widget, Qubit, QReg, CReg, Gate, StateVec, DensityMat, BlochVec, Circuit. Example: let q: QReg<3> = qreg(3). |
| Event | onParseError / onTypeCheck / onCompileTarget / onQuantumSimulate | CompilerSdkCallback | Required (for SDK) | SDK/compiler hooks for syntax diagnostics, type inference, target codegen (Flutter/Dart/Web/Electron/QASM), and simulation. Example: onCompileTarget: (target, ast) => emitCode(target, ast) . |
| Child / Children | astNodes / uiTree / quantumCircuitDag | AstNode / WidgetNode / DagNode | Required (for SDK) | Structured AST, adaptive widget tree, and quantum DAG nodes produced by Lumex parser/compiler. Example: ProgramNode containing UiNode and QuantumCircuitNode. |

**Lumex Language Runnable Examples (Adaptive UI, Dual/Triple Fold, Color Grading, Animation & Quantum)**

```
// Lumex (.lumex) Example 1: Always-Adaptive UI with Fold2/Fold3, Color Grading, Fluidity & Spring Animation
module lumex.demo.adaptive_quantum_studio

import lumex.ui.*
import lumex.quantum.*
import lumex.motion.*

var selected_shots: Int = 1024
var fold_mode: String = "auto"

adaptive ui QuantumStudioView {
    breakpoint compact (<600dp) { columns: 1, spacing: 10 }
    breakpoint medium (600..839dp) { columns: 2, spacing: 14 }
    breakpoint expanded (>=840dp) { columns: 3, spacing: 18 }

    fold2 hinge_avoidance: true, posture: "book" {
        left_pane: GatePaletteColumn
        right_pane: CircuitAndHistogramColumn
    }

    fold3 hinge_avoidance: true, posture: "triPane" {
        pane_1: GatePaletteColumn
        pane_2: CircuitCanvasColumn
        pane_3: BlochAndMetricsColumn
    }

    fluidity: 0.92, sensitivity: "high"
    grade: { exposure: 0.02, contrast: 1.06, saturation: 1.08 }
    gradient: linear(135deg, #0B1120, #1E1B4B, #0F766E)
    animate: spring(mass: 0.85, stiffness: 290, damping: 23)

    column(gap: 14, cross_axis: "stretch") {
        text(
            value: "Lumex Quantum & Adaptive UI Engine",
            font_size: 20,
            font_weight: "bold",
            font_style: "normal",
            color: "#F8FAFC",
            text_align: "start",
            max_lines: 2,
            overflow: "ellipsis"
        )
        button(
            label: "Run Bell & GHZ Circuit",
            on_click: () => run_quantum_workflow(selected_shots)
        )
    }
}

// Lumex (.lumex) Example 2: Quantum Circuit, Dirac/Gate Keywords, Statevector & Bloch Inspection
quantum fn run_quantum_workflow(shots: Int) -> Map<String, Int> {
    let q: QReg<2> = allocate_qubits(2, ancilla: 0)
    apply_gate("H", targets: [q[0]])
    apply_gate("CX", targets: [q[1]], controls: [q[0]]) // Prepares |Φ+⟩ = (|00⟩ + |11⟩)/√2

    let sv: StateVec = compute_statevector(q)
    let bloch_0: BlochVec = bloch_coords(q[0])
    let exp_zz: Float = expectation_value("Z0 ⊗ Z1", state: sv)
    let result: Map<String, Int> = measure_basis(q, basis: "Z", shots: shots)

    agi.emit_observation({
        state: "|Φ+⟩",
        bloch_theta: bloch_0.theta,
        bloch_phi: bloch_0.phi,
        expectation_zz: exp_zz,
        counts: result
    })

    return result
}
```

## 10. Master Summary Matrix (192+ Widgets, 677 Glyph/Palette Entries, Quantum Functions & Lumex SDK)

Summary index verifying complete inclusion of prior widgets, Flutter 3.47 widgets, dual/triple fold layouts, extended data/media/code/chart/picker/AGI/quantum widgets, quantum functions/keywords, the 677-entry Unicode glyph/UI palette with usage examples, and Lumex language syntax. The 677 entries are a UI palette, not a third standard-library keyword numbering.

| Domain & Count | Included Elements | Key Properties & Spec | Key Events | Child / Children |
| --- | --- | --- | --- | --- |
| Universal Base Mixin (1) | Adaptive/AGI/Fold/Color/Motion | widgetId, breakpoints, foldPostures, fluidity/sensitivity, colorGrading/gradient, animationSpec, agiIntent | onInit/Dispose, onFoldOrViewportAdapt, onSensitivityGesture, onAnimationComplete | child / children / slots (Optional) |
| Layout & Fold Containers (32) | Column, Row, Flex, Wrap, Flow, Stack, IndexedStack, Positioned, DualFoldLayout, TripleFoldLayout, FoldZone, HingeSpacer, Grids, Slivers, Scrollers, Card, Material, Surface, SafeArea, AdaptiveScaffold, SplitView, MasterDetailPane | children, direction, index, hingeZones, foldPosture, panels, paneWeights, columnsByBreakpoint, scrollDirection, physics, gradient/colorGrading | onLayoutBoundsChanged, onWrapTriggered, onPostureChange, onGridColumnsChanged, onScroll, onPaneSplitChange | children / panels / body / panes (Required) |
| Layout Modifiers & Wrappers (18) | Padding, Align, Center, SizedBox, AspectRatio, FractionallySizedBox, ConstrainedBox, IntrinsicHeight, IntrinsicWidth, Expanded, Flexible, Spacer, LayoutBuilder, OrientationBuilder, MediaQuery, Visibility, IgnorePointer, AbsorbPointer | padding, alignment, width/height, aspectRatio, flex, builder, visible, ignoring, absorbing | onConstraintsResolved, onOrientationChange, onVisibilityChanged | child (Required except Spacer) |
| Typography, Media, Code, Charts & Display (27) | Text, RichText, SelectableText, DefaultTextStyle, RichTextEditor, Icon, Image, FadeInImage, CircleAvatar, Chips (6), Badge, Divider, VerticalDivider, Placeholder, VideoPlayer, AudioPlayer, WaveformView, PdfViewer, CodeEditor, SyntaxHighlighter, DiffViewer, Chart, Sparkline, Gauge | value/text, fontSize, fontStyle, fontWeight, color, textAlign, maxLines, overflow, gradientShader, colorGrading, source, code, series | onTap, onChange, onSelected, onCodeChange, onPlaybackStateChange, onDataPointHover | child / children / slots (Optional) |
| Buttons, Form Inputs, Pickers & Gestures (63) | Elevated/Filled/Tonal/Outlined/Text/Icon/Segmented/FAB/Back/Close Buttons, TextField, TextFormField, SearchBar, SearchAnchor, Checkbox/Tile, Radio/Tile/RadioGroup, Switch/Tile, Slider, RangeSlider, DropdownMenu, DropdownButton, Autocomplete, Form, FormField, OtpInput, RatingBar, ColorPicker, FilePicker, DropZone, SignaturePad, Date/Time/RangePickers, GestureDetector, InkWell, InkResponse, Focus, FocusScope, Actions, Shortcuts, Dismissible, Draggable, LongPressDraggable, DragTarget, InteractiveViewer, ReorderableListView, PopupMenuButton | onPressed/onChanged/value/controller, decoration/entries/options, min/max/divisions, length/color/files/strokes, scaleEnabled/panEnabled | onPressed, onChange, onSubmitted, onSelectionChanged, onFilesDropped, onPanUpdate, onScaleUpdate, onReorder | child / prefix / suffix / leading / trailing (Optional) |
| Fluidity, Color Grading, Shaders & Motion (26) | AnimatedContainer, AnimatedOpacity, AnimatedPadding, AnimatedAlign, AnimatedPositioned, AnimatedSwitcher, AnimatedCrossFade, AnimatedSize, AnimatedPhysicalModel, AnimatedDefaultTextStyle, AnimatedList, AnimatedGrid, Hero, PageRouteBuilder, SlideTransition, ScaleTransition, FadeTransition, RotationTransition, SizeTransition, DecoratedBoxTransition, CustomPainter, BackdropFilter, ShaderMask, ClipRRect, ClipPath, ColorFiltered | duration, curve, tag, animation/turns/scale, painter, shaderCallback, filter, colorFilter, clipper, blendMode | onEnd, onTransitionCompleted, onPaintFrame | child (Widget, Required) |
| Navigation, Data Views, Overlays, AGI & Quantum UI (34) | AppBar, SliverAppBar, BottomAppBar, NavigationBar, NavigationRail, Drawer, TabBar, TabBarView, DefaultTabController, Breadcrumb, Pagination, Stepper, Timeline, CalendarView, DataTable, PaginatedDataTable, TreeView, HierarchicalList, ListTile, ExpansionTile, CarouselView, AlertDialog, Dialog, SimpleDialog, BottomSheet, showModalBottomSheet, DraggableScrollableSheet, SnackBar, ScaffoldMessenger, Circular/LinearProgressIndicator, RefreshIndicator, Tooltip, QuantumCircuitCanvas, BlochSphereView, ProbabilityHistogram, AgiStreamBubble, AgiActionChip | title, destinations, tabs, steps, columns/rows, nodes, content/child/message/value, circuit, blochVector, counts, streamChunks | onDestinationSelected, onStepContinue, onSelectChanged, onSort, onRefresh, onDismissed, onGateDrop, onApproveAction | content / child / children / tab views (Required) |
| Quantum Functions, Keywords & Keywords (Detailed) | allocateQubits, resetQubit, barrier, applyGate, entangleBellPair, qft, measureBasis, midCircuitMeasure, computeStatevector, computeDensityMatrix, blochCoords, fidelity, purity, vonNeumannEntropy, expectationValue, runVqe, runQaoa + \|ψ⟩, ⟨φ\|, H, X, Y, Z, S, T, CX, CZ, SWAP, CCX, RX/RY/RZ, †, ⊗, ρ, ℋ, T1, T2 | Detailed function signatures, Dirac/gate/observable tokens, and concrete usage examples | onQuantumCircuitChanged, onMeasurementComplete, onDecoherenceWarning, onKeywordInsert | circuitCanvas / blochView / histogramChart / keywordPalette (Optional) |
| Unicode Glyph/UI Palette (677 Entries + Examples) | Arithmetic/Relational (70), Logic/Boolean (45), Sets/Functions (52), Calculus/LinearAlg/Quantum (70), Arrows (103), Geometry/Shapes/UI (119), Greek (53), Currency/Units/Status (97), Box-Drawing (68) | Grouped 677 Unicode glyph/palette entries with explicit meaning and usage examples per group | onKeywordSelect, onKeywordCopy | keywordGrid / categoryTabs (Optional) |
| Lumex Language Syntax & SDK (1 Spec) | module, import, class, let, const, var, fn, return, store, screen, ui, adaptive, breakpoint, fold2, fold3, posture, fluid, sensitivity, grade, gradient, animate, spring, shader, agi, quantum, qubit, qreg, creg, gate, measure | Complete Lumex (.lumex) core keywords, types, adaptive/fold/color/motion/quantum design blocks, and code examples for AI coding-agent SDK updates | onParseError, onTypeCheck, onCompileTarget, onQuantumSimulate | astNodes / uiTree / quantumCircuitDag (Required) |
