//! `DataTable`: a heading row over rows of cells, with an optional selection column.
//!
//! Children are `DataRow` nodes; each row's children are its cells (a `DataCell` or any node).
//! Headings come from the `columns` prop (comma-separated labels), or from `DataColumn` children's
//! `label` props when the table has them. Props:
//! - `sortColumnIndex` and `sortAscending`: draw the sort arrow on that heading (ascending by default).
//! - `showCheckboxColumn` (default true): a leading column with a checkbox in the heading row.
//! - `showBottomBorder`: a line under the last row. Row separators are always drawn.
//! - `dividerThickness` (1): thickness of the separators and heading line.
//! - `columnSpacing` (56) and `horizontalMargin` (24): space between columns and at the table's edges.
//! - `dataRowMinHeight` (48), `headingRowHeight` (56): row heights; a row grows to fit its tallest cell.
//! - `headingRowColor`, `dataRowColor`: fills for the heading row and the data rows.
//!
//! Selection: a `DataRow` with `selected: true` is tinted and its checkbox is ticked. Tapping a
//! row (anywhere in it) fires the row's `onSelectChanged` with payload `value` set to the opposite of
//! `selected`. The heading checkbox is ticked when every row is selected and shows a dash when some
//! are; tapping it fires `onSelectAll` with `value` "true", or "false" when every row is selected.
//!
//! Sorting: tapping a heading fires `onSort` (on that `DataColumn`, else on the table) with payload
//! `columnIndex` and `ascending`. Tapping the sorted column flips the direction; another column
//! starts ascending. The app sorts its rows and sets `sortColumnIndex` and `sortAscending`.
//! `dataTextStyle`, `headingTextStyle`, `decoration`, `border`, `clipBehavior`, `checkboxHorizontalMargin`
//! and the other row-level styling props are accepted but drawn with the default text and line styles.

use super::*;

const HEADING_H: f32 = 56.0;
const ROW_MIN_H: f32 = 48.0;
const MARGIN: f32 = 24.0;
const SPACING: f32 = 56.0;
const CHECK_COL: f32 = 48.0;
const CHECK_BOX: f32 = 18.0;
const TEXT_SIZE: f32 = 14.0;
const ARROW: f32 = 18.0;
const ARROW_GAP: f32 = 4.0;

fn headings(node: &UiNode) -> Vec<String> {
    let from_columns: Vec<&UiNode> = node.children.iter().filter(|c| c.kind == "DataColumn").collect();
    if !from_columns.is_empty() {
        return from_columns.iter().map(|c| label_of(c).to_string()).collect();
    }
    text_of(node, "columns").map(|s| s.split(',').map(|t| t.trim().to_string()).collect()).unwrap_or_default()
}

fn row_nodes(node: &UiNode) -> Vec<&UiNode> {
    node.children.iter().filter(|c| c.kind == "DataRow").collect()
}

fn row_selected(row: &UiNode) -> bool {
    matches!(row.props.get("selected"), Some(PropValue::Bool(true)))
}

/// How many rows are selected, against how many there are.
fn selection(node: &UiNode) -> (usize, usize) {
    let rows = row_nodes(node);
    (rows.iter().filter(|r| row_selected(r)).count(), rows.len())
}

fn rows_of(node: &UiNode) -> Vec<Vec<&UiNode>> {
    node.children.iter().filter(|c| c.kind == "DataRow").map(|row| row.children.iter().collect()).collect()
}

fn show_checkbox(node: &UiNode) -> bool {
    !matches!(node.props.get("showCheckboxColumn"), Some(PropValue::Bool(false)))
}

fn check_w(node: &UiNode) -> f32 {
    if show_checkbox(node) { CHECK_COL } else { 0.0 }
}

fn heading_h(node: &UiNode) -> f32 {
    num(node.props.get("headingRowHeight")).unwrap_or(HEADING_H).max(0.0)
}

fn row_min_h(node: &UiNode) -> f32 {
    num(node.props.get("dataRowMinHeight")).unwrap_or(ROW_MIN_H).max(0.0)
}

fn divider_t(node: &UiNode) -> f32 {
    num(node.props.get("dividerThickness")).unwrap_or(1.0).max(0.0)
}

fn spacing(node: &UiNode) -> f32 {
    num(node.props.get("columnSpacing")).unwrap_or(SPACING).max(0.0)
}

fn margin(node: &UiNode) -> f32 {
    num(node.props.get("horizontalMargin")).unwrap_or(MARGIN).max(0.0)
}

/// Column widths: each as wide as its heading or its widest cell.
fn column_widths(node: &UiNode, rows: &[Vec<&UiNode>], avail_w: f32) -> Vec<f32> {
    let names = headings(node);
    let count = rows.iter().map(Vec::len).max().unwrap_or(0).max(names.len());
    (0..count)
        .map(|i| {
            let head_w = names.get(i).map(|n| text_size(n, TEXT_SIZE).0 + ARROW + ARROW_GAP).unwrap_or(0.0);
            let cell_w = rows.iter().filter_map(|r| r.get(i)).map(|c| super::super::measure(c, avail_w).0).fold(0.0, f32::max);
            head_w.max(cell_w)
        })
        .collect()
}

fn row_heights(node: &UiNode, rows: &[Vec<&UiNode>], widths: &[f32]) -> Vec<f32> {
    rows.iter()
        .map(|row| row.iter().enumerate().map(|(i, cell)| super::super::measure(cell, widths[i]).1).fold(row_min_h(node), f32::max))
        .collect()
}

/// Where the first column starts, relative to the table's left edge.
fn first_column_x(node: &UiNode) -> f32 {
    margin(node) + check_w(node)
}

pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    let style = style_of(node);
    let inner_w = (avail_w - style.padding.horizontal()).max(0.0);
    let rows = rows_of(node);
    let widths = column_widths(node, &rows, inner_w);
    let body: f32 = row_heights(node, &rows, &widths).iter().sum();
    (avail_w, heading_h(node) + body + style.padding.vertical())
}

/// Places the cells of every row. Each row's cells are centred vertically in the row.
pub fn place<'a>(node: &'a UiNode, x: f32, y: f32, avail_w: f32, depth: usize, clip: Clip, out: &mut Vec<Placed<'a>>) {
    let rows = rows_of(node);
    let widths = column_widths(node, &rows, avail_w);
    let heights = row_heights(node, &rows, &widths);
    let mut row_y = y + heading_h(node);
    for (row, &row_h) in rows.iter().zip(&heights) {
        let mut cell_x = x + first_column_x(node);
        for (i, cell) in row.iter().enumerate() {
            let col_w = widths[i];
            let cell_h = super::super::measure(cell, col_w).1;
            let cell_y = row_y + (row_h - cell_h).max(0.0) / 2.0;
            super::super::place(cell, cell_x, cell_y, (col_w, cell_h), (Some(col_w), None), depth + 1, clip, out);
            cell_x += col_w + spacing(node);
        }
        row_y += row_h;
    }
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let node = p.node;
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let rows = rows_of(node);
    let inner_w = (f.w - style.padding.horizontal()).max(0.0);
    let widths = column_widths(node, &rows, inner_w);
    let heights = row_heights(node, &rows, &widths);
    let x0 = f.x + style.padding.left;
    let y0 = f.y + style.padding.top;
    let total_w = first_column_x(node) + widths.iter().sum::<f32>() + spacing(node) * widths.len().saturating_sub(1) as f32 + margin(node);
    let head_h = heading_h(node);
    let line = divider_t(node);

    if let Some(color) = node.props.get("headingRowColor").and_then(rgb_of) {
        kit::fill_rounded(pixmap, Bounds { x: x0, y: y0, w: total_w, h: head_h }, 0.0, tone(color, d), 255, clip);
    }
    let mut row_y = y0 + head_h;
    if let Some(color) = node.props.get("dataRowColor").and_then(rgb_of) {
        let body: f32 = heights.iter().sum();
        kit::fill_rounded(pixmap, Bounds { x: x0, y: row_y, w: total_w, h: body }, 0.0, tone(color, d), 255, clip);
    }

    // Headings: bold labels, with the sort arrow on the sorted column.
    let names = headings(node);
    let sort_col = num(node.props.get("sortColumnIndex")).map(|n| n.max(0.0) as usize);
    let ascending = !matches!(node.props.get("sortAscending"), Some(PropValue::Bool(false)));
    let mut cx = x0 + first_column_x(node);
    let cy = y0 + head_h / 2.0;
    for (i, name) in names.iter().enumerate() {
        let col_w = widths.get(i).copied().unwrap_or(0.0);
        label(pixmap, font, name, cx + PAD, cy, TEXT_SIZE, Weight::Medium, p.clip, tone(palette::ON_SURFACE, d));
        if sort_col == Some(i) {
            let text_w = text_size(name, TEXT_SIZE).0;
            let glyph = if ascending { "arrow_upward" } else { "arrow_downward" };
            let frame = Frame { x: cx + PAD + text_w + ARROW_GAP, y: cy - ARROW / 2.0, w: ARROW, h: ARROW, depth: f.depth };
            draw_glyph(pixmap, glyph, frame, tone(palette::ON_SURFACE_MUTED, d), p.clip);
        }
        cx += col_w + spacing(node);
    }
    let bx = x0 + margin(node) + (CHECK_COL - CHECK_BOX) / 2.0;
    let (picked, total) = selection(node);
    if show_checkbox(node) {
        let mark = if total > 0 && picked == total {
            Some("check")
        } else if picked > 0 {
            Some("remove")
        } else {
            None
        };
        check_box(pixmap, bx, cy, mark, d, f.depth, p.clip);
    }

    // Selected rows are tinted; each row has its own checkbox.
    let mut sel_y = y0 + head_h;
    for (row, h) in row_nodes(node).iter().zip(&heights) {
        let picked = row_selected(row);
        if picked {
            let tint = kit::mix(palette::PRIMARY, palette::SURFACE, 0.88);
            kit::fill_rounded(pixmap, Bounds { x: x0, y: sel_y, w: total_w, h: *h }, 0.0, tone(tint, d), 255, clip);
        }
        if show_checkbox(node) {
            check_box(pixmap, bx, sel_y + h / 2.0, picked.then_some("check"), d, f.depth, p.clip);
        }
        sel_y += h;
    }

    // Heading line, then a separator under each row (and under the last one when asked).
    kit::fill_rounded(pixmap, Bounds { x: x0, y: y0 + head_h - line, w: total_w, h: line }, 0.0, tone(DIVIDER_COLOR, d), 255, clip);
    let last = heights.len();
    for (k, h) in heights.iter().enumerate() {
        row_y += h;
        if k + 1 < last || on_bottom_border(node) {
            kit::fill_rounded(pixmap, Bounds { x: x0, y: row_y - line, w: total_w, h: line }, 0.0, tone(DIVIDER_COLOR, d), 255, clip);
        }
    }
}

/// An 18px checkbox centred on `cy`: an outline when empty, a filled box with `mark` otherwise.
fn check_box(pixmap: &mut Pixmap, x: f32, cy: f32, mark: Option<&str>, d: bool, depth: usize, clip: Clip) {
    let box_ = Bounds { x, y: cy - CHECK_BOX / 2.0, w: CHECK_BOX, h: CHECK_BOX };
    match mark {
        Some(glyph) => {
            kit::fill_rounded(pixmap, box_, 2.0, tone(palette::PRIMARY, d), 255, clip_rect(clip));
            let frame = Frame { x: box_.x + 1.0, y: box_.y + 1.0, w: CHECK_BOX - 2.0, h: CHECK_BOX - 2.0, depth };
            draw_glyph(pixmap, glyph, frame, tone(palette::ON_PRIMARY, d), clip);
        }
        None => kit::stroke_rounded(pixmap, box_, 2.0, 1.5, tone(palette::ON_SURFACE_MUTED, d), clip_rect(clip)),
    }
}

fn on_bottom_border(node: &UiNode) -> bool {
    matches!(node.props.get("showBottomBorder"), Some(PropValue::Bool(true)))
}

/// A tap on the heading checkbox reports `onSelectAll`, on a heading reports `onSort`, and on a
/// data row reports that row's `onSelectChanged`.
pub fn press(node: &UiNode, frame: Frame, x: f32, y: f32) -> Option<(String, BTreeMap<String, String>)> {
    let style = style_of(node);
    let top = frame.y + style.padding.top;
    let left = frame.x + style.padding.left;
    let head_h = heading_h(node);
    if y < top {
        return None;
    }
    if y < top + head_h {
        let check_left = left + margin(node);
        if show_checkbox(node) && x >= check_left && x < check_left + CHECK_COL {
            let (picked, total) = selection(node);
            let value = !(total > 0 && picked == total);
            return Some((handler_of(node, "onSelectAll")?, BTreeMap::from([("value".to_string(), value.to_string())])));
        }
        return sort_press(node, frame, x);
    }
    let rows = rows_of(node);
    let inner_w = (frame.w - style.padding.horizontal()).max(0.0);
    let widths = column_widths(node, &rows, inner_w);
    let mut row_y = top + head_h;
    for (row, h) in row_nodes(node).into_iter().zip(row_heights(node, &rows, &widths)) {
        if y < row_y + h {
            let handler = handler_of(row, "onSelectChanged")?;
            let value = (!row_selected(row)).to_string();
            return Some((handler, BTreeMap::from([("value".to_string(), value)])));
        }
        row_y += h;
    }
    None
}

/// Which heading `x` falls in, and the `onSort` payload for tapping it.
fn sort_press(node: &UiNode, frame: Frame, x: f32) -> Option<(String, BTreeMap<String, String>)> {
    let style = style_of(node);
    let rows = rows_of(node);
    let inner_w = (frame.w - style.padding.horizontal()).max(0.0);
    let widths = column_widths(node, &rows, inner_w);
    let mut cx = frame.x + style.padding.left + first_column_x(node);
    let gap = spacing(node);
    let index = widths.iter().position(|w| {
        let hit = x >= cx && x < cx + w + gap / 2.0;
        cx += w + gap;
        hit
    })?;
    let column = node.children.iter().filter(|c| c.kind == "DataColumn").nth(index);
    let handler = column.and_then(|c| handler_of(c, "onSort")).or_else(|| handler_of(node, "onSort"))?;
    let sorted = num(node.props.get("sortColumnIndex")).map(|n| n.max(0.0) as usize) == Some(index);
    let ascending = !matches!(node.props.get("sortAscending"), Some(PropValue::Bool(false)));
    let next = if sorted { !ascending } else { true };
    Some((
        handler,
        BTreeMap::from([("columnIndex".to_string(), index.to_string()), ("ascending".to_string(), next.to_string())]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;

    fn table_with(check: bool, selected: [bool; 2]) -> UiNode {
        let mut node = UiNode::new("DataTable")
            .prop("columns", PropValue::Str("Name,Age".into()))
            .prop("showCheckboxColumn", PropValue::Bool(check))
            .prop("padding", PropValue::Int(0))
            .event("onSelectAll", "selectAll")
            .event("onSort", "sortBy");
        for ((name, age), picked) in [("Ada", "36"), ("Linus", "54")].into_iter().zip(selected) {
            let row = UiNode::new("DataRow")
                .prop("selected", PropValue::Bool(picked))
                .event("onSelectChanged", if name == "Ada" { "pickAda" } else { "pickLinus" })
                .child(UiNode::new("Text").with_label(name))
                .child(UiNode::new("Text").with_label(age));
            node = node.child(row);
        }
        node
    }

    fn table(check: bool) -> UiNode {
        table_with(check, [false, false])
    }

    const FRAME: Frame = Frame { x: 0.0, y: 0.0, w: 400.0, h: 200.0, depth: 0 };

    #[test]
    fn tapping_a_row_toggles_its_selection() {
        let node = table_with(true, [false, true]);
        let (handler, payload) = press(&node, FRAME, 200.0, HEADING_H + 10.0).expect("first row");
        assert_eq!((handler.as_str(), payload["value"].as_str()), ("pickAda", "true"));
        let (handler, payload) = press(&node, FRAME, 200.0, HEADING_H + ROW_MIN_H + 10.0).expect("second row");
        assert_eq!((handler.as_str(), payload["value"].as_str()), ("pickLinus", "false"));
        assert!(press(&node, FRAME, 200.0, HEADING_H + 2.0 * ROW_MIN_H + 10.0).is_none(), "below the rows");
    }

    #[test]
    fn select_all_clears_when_every_row_is_selected() {
        let (_, payload) = press(&table_with(true, [true, true]), FRAME, MARGIN + 10.0, 10.0).expect("checkbox");
        assert_eq!(payload["value"], "false");
        let (_, payload) = press(&table_with(true, [true, false]), FRAME, MARGIN + 10.0, 10.0).expect("checkbox");
        assert_eq!(payload["value"], "true");
    }

    #[test]
    fn tapping_a_heading_reports_sort() {
        let node = table(false);
        let (handler, payload) = press(&node, FRAME, MARGIN + 5.0, 10.0).expect("first heading");
        assert_eq!(handler, "sortBy");
        assert_eq!((payload["columnIndex"].as_str(), payload["ascending"].as_str()), ("0", "true"));
        let sorted = table(false).prop("sortColumnIndex", PropValue::Int(0));
        let (_, payload) = press(&sorted, FRAME, MARGIN + 5.0, 10.0).expect("sorted heading");
        assert_eq!(payload["ascending"], "false", "tapping the sorted column flips it");
        let widths = column_widths(&node, &rows_of(&node), 400.0);
        let (_, payload) = press(&node, FRAME, MARGIN + widths[0] + SPACING + 5.0, 10.0).expect("second heading");
        assert_eq!(payload["columnIndex"], "1");
    }

    #[test]
    fn rows_stack_under_the_heading_and_cells_sit_in_columns() {
        let root = table(false);
        let placed = layout(&root, 400.0, 400.0);
        let cells: Vec<&Placed> = placed.iter().filter(|p| p.node.kind == "Text").collect();
        assert_eq!(cells.len(), 4);
        assert_eq!(cells[0].frame.x, cells[2].frame.x, "first column lines up");
        assert!(cells[2].frame.y > cells[0].frame.y);
        assert!(cells[1].frame.x > cells[0].frame.x + cells[0].frame.w - 1.0, "second column starts after the first");
    }

    #[test]
    fn heading_checkbox_reports_select_all() {
        let node = table(true);
        let (handler, payload) = press(&node, FRAME, MARGIN + 10.0, 10.0).expect("checkbox");
        assert_eq!(handler, "selectAll");
        assert_eq!(payload["value"], "true");
        let (handler, _) = press(&table(false), FRAME, MARGIN + 10.0, 10.0).expect("no checkbox column: a heading");
        assert_eq!(handler, "sortBy");
    }

    #[test]
    fn checkbox_column_shifts_the_cells() {
        let (checked, plain) = (table(true), table(false));
        let with = layout(&checked, 400.0, 400.0);
        let without = layout(&plain, 400.0, 400.0);
        let first = |p: &[Placed]| p.iter().find(|p| p.node.kind == "Text").expect("cell").frame.x;
        assert_eq!(first(&with) - first(&without), CHECK_COL);
    }
}
