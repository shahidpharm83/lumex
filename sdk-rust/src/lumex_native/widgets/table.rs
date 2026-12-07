//! `Table`: rows of cells that share column widths.
//!
//! Children are rows: a `TableRow` node whose children are its cells, or a bare cell, which is a
//! row of one. Props:
//! - `columnWidths`: comma-separated, one entry per column. An entry is a number of pixels (fixed),
//!   a percentage such as `30%` of the table's width, `intrinsic` (the widest cell in the column),
//!   or `flex` / `2fr` for a share of the width left over after the others.
//! - `defaultColumnWidth`: the same grammar, for columns without an entry (default `flex`).
//! - `defaultVerticalAlignment`: where a cell sits in a row taller than it: `top` (default), `middle`,
//!   `bottom`, `fill` (stretched to the row's height), `intrinsicHeight` (as `top`), or `baseline`
//!   (cells' first text baselines line up, and the row grows to fit). A cell's own
//!   `verticalAlignment` (as on `TableCell`) overrides it. A cell with no text sits at the top.
//! - `textBaseline`: `alphabetic` or `ideographic`; both use the same baseline here.
//! - `textDirection`: `rtl` puts the first column on the right. Inherited from a `Directionality`.
//! - `border`: `true` draws the grid lines between rows and columns and around the table.
//!
//! A table has no events.

use super::*;

/// Thickness of a grid line.
const LINE_W: f32 = 1.0;

#[derive(Clone, Copy)]
enum Column {
    Fixed(f32),
    Fraction(f32),
    Intrinsic,
    Flex(f32),
}

fn parse_column(spec: &str) -> Column {
    let t = spec.trim();
    if t.eq_ignore_ascii_case("intrinsic") {
        return Column::Intrinsic;
    }
    if t.eq_ignore_ascii_case("flex") {
        return Column::Flex(1.0);
    }
    if let Some(p) = t.strip_suffix('%') {
        return Column::Fraction(p.trim().parse::<f32>().unwrap_or(0.0).max(0.0) / 100.0);
    }
    if let Some(n) = t.strip_suffix("fr") {
        return Column::Flex(n.trim().parse::<f32>().unwrap_or(1.0).max(0.0));
    }
    match t.parse::<f32>() {
        Ok(px) => Column::Fixed(px.max(0.0)),
        Err(_) => Column::Flex(1.0),
    }
}

/// The cells of each row. A `TableRow` contributes its children; any other child is a row of one cell.
fn rows_of(node: &UiNode) -> Vec<Vec<&UiNode>> {
    node.children
        .iter()
        .map(|row| if row.kind == "TableRow" { row.children.iter().collect() } else { vec![row] })
        .collect()
}

fn column_specs(node: &UiNode, count: usize) -> Vec<Column> {
    let listed: Vec<Column> = text_of(node, "columnWidths").map(|s| s.split(',').map(parse_column).collect()).unwrap_or_default();
    let default = parse_column(text_of(node, "defaultColumnWidth").unwrap_or("flex"));
    (0..count).map(|i| listed.get(i).copied().unwrap_or(default)).collect()
}

/// Column widths for a table `inner_w` wide. Fixed, percentage and intrinsic columns take their
/// size first; flex columns share what is left.
fn column_widths(node: &UiNode, rows: &[Vec<&UiNode>], inner_w: f32) -> Vec<f32> {
    let count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let specs = column_specs(node, count);
    let mut widths = vec![0.0; count];
    let mut used = 0.0;
    let mut weight = 0.0;
    for (i, spec) in specs.iter().enumerate() {
        match *spec {
            Column::Fixed(w) => widths[i] = w,
            Column::Fraction(f) => widths[i] = inner_w * f,
            Column::Intrinsic => {
                widths[i] = rows
                    .iter()
                    .filter_map(|r| r.get(i))
                    .map(|cell| super::super::measure(cell, inner_w).0)
                    .fold(0.0, f32::max)
            }
            Column::Flex(f) => {
                weight += f;
                continue;
            }
        }
        used += widths[i];
    }
    let leftover = (inner_w - used).max(0.0);
    for (i, spec) in specs.iter().enumerate() {
        if let Column::Flex(f) = spec {
            widths[i] = if weight > 0.0 { leftover * f / weight } else { 0.0 };
        }
    }
    widths
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Top,
    Middle,
    Bottom,
    Fill,
    Baseline,
}

fn parse_align(value: &str) -> Align {
    let v = value.rsplit('.').next().unwrap_or(value).to_ascii_lowercase();
    match v.as_str() {
        "middle" | "center" => Align::Middle,
        "bottom" => Align::Bottom,
        "fill" => Align::Fill,
        "baseline" => Align::Baseline,
        _ => Align::Top,
    }
}

/// A cell's alignment: its own `verticalAlignment`, else the table's default.
fn align_of(table: &UiNode, cell: &UiNode) -> Align {
    text_of(cell, "verticalAlignment").or_else(|| text_of(table, "defaultVerticalAlignment")).map_or(Align::Top, parse_align)
}

/// Whether the columns run right to left.
fn is_rtl(node: &UiNode) -> bool {
    text_of(node, "textDirection").is_some_and(|d| d.to_ascii_lowercase().ends_with("rtl"))
}

/// The distance from a node's top to its first line of text when it is `w` wide, matching where
/// a `Text` draws its first line.
/// Anything else uses its first child's baseline, below its own top padding. `None` without text.
pub fn first_baseline(node: &UiNode, w: f32) -> Option<f32> {
    let style = style_of(node);
    if node.kind == "Text" {
        let _ = w;
        return Some(super::super::text_baseline(0.0, node));
    }
    let child = node.children.first()?;
    first_baseline(child, (w - style.padding.horizontal()).max(0.0)).map(|b| b + style.padding.top)
}

/// Each row's layout: its height, and for a baseline row, where the shared baseline is.
struct RowLayout {
    height: f32,
    baseline: Option<f32>,
}

/// The height of each row: its tallest cell at its column's width. Baseline-aligned cells are lined
/// up on their first baseline first, so the row is as tall as the most text above it plus the most
/// below it, if that is more.
fn row_layouts(node: &UiNode, rows: &[Vec<&UiNode>], widths: &[f32]) -> Vec<RowLayout> {
    rows.iter()
        .map(|row| {
            let mut height: f32 = 0.0;
            let (mut above, mut below): (Option<f32>, f32) = (None, 0.0);
            for (i, cell) in row.iter().enumerate() {
                let h = super::super::measure(cell, widths[i]).1;
                match (align_of(node, cell), first_baseline(cell, widths[i])) {
                    (Align::Baseline, Some(b)) => {
                        above = Some(above.map_or(b, |a| a.max(b)));
                        below = below.max(h - b);
                    }
                    _ => height = height.max(h),
                }
            }
            if let Some(a) = above {
                height = height.max(a + below);
            }
            RowLayout { height, baseline: above }
        })
        .collect()
}

fn row_heights(node: &UiNode, rows: &[Vec<&UiNode>], widths: &[f32]) -> Vec<f32> {
    row_layouts(node, rows, widths).iter().map(|r| r.height).collect()
}

/// Where a cell sits down its row and how tall it is drawn.
fn cell_slot(node: &UiNode, cell: &UiNode, col_w: f32, row: &RowLayout) -> (f32, f32) {
    let cell_h = super::super::measure(cell, col_w).1;
    let spare = (row.height - cell_h).max(0.0);
    match align_of(node, cell) {
        Align::Middle => (spare / 2.0, cell_h),
        Align::Bottom => (spare, cell_h),
        Align::Fill => (0.0, row.height),
        Align::Baseline => match (row.baseline, first_baseline(cell, col_w)) {
            (Some(shared), Some(own)) => ((shared - own).max(0.0), cell_h),
            _ => (0.0, cell_h),
        },
        Align::Top => (0.0, cell_h),
    }
}

/// The x of each column's left edge, from the table's inner left edge. Right to left, the first
/// column sits against the right edge.
fn column_lefts(node: &UiNode, widths: &[f32], inner_w: f32) -> Vec<f32> {
    let mut x = 0.0;
    widths
        .iter()
        .map(|w| {
            let left = if is_rtl(node) { inner_w - x - w } else { x };
            x += w;
            left
        })
        .collect()
}

pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    let style = style_of(node);
    let inner_w = (avail_w - style.padding.horizontal()).max(0.0);
    let rows = rows_of(node);
    let widths = column_widths(node, &rows, inner_w);
    let total: f32 = row_heights(node, &rows, &widths).iter().sum();
    (avail_w, total + style.padding.vertical())
}

/// Places every cell at its row and column. The table's own frame is placed by the caller.
pub fn place<'a>(node: &'a UiNode, x: f32, y: f32, inner_w: f32, depth: usize, clip: Clip, out: &mut Vec<Placed<'a>>) {
    let rows = rows_of(node);
    let widths = column_widths(node, &rows, inner_w);
    let lefts = column_lefts(node, &widths, inner_w);
    let mut row_y = y;
    for (row, layout) in rows.iter().zip(row_layouts(node, &rows, &widths)) {
        for (i, cell) in row.iter().enumerate() {
            let col_w = widths[i];
            let (dy, cell_h) = cell_slot(node, cell, col_w, &layout);
            let fixed_h = (align_of(node, cell) == Align::Fill).then_some(cell_h);
            super::super::place(cell, x + lefts[i], row_y + dy, (col_w, cell_h), (Some(col_w), fixed_h), depth + 1, clip, out);
        }
        row_y += layout.height;
    }
}

/// Draws the grid lines when `border` is set. Cells draw themselves.
pub fn paint_grid(pixmap: &mut Pixmap, p: &Placed<'_>) {
    if !on(p.node, "border") {
        return;
    }
    let style = style_of(p.node);
    let f = p.frame;
    let (x0, y0) = (f.x + style.padding.left, f.y + style.padding.top);
    let inner_w = (f.w - style.padding.horizontal()).max(0.0);
    let rows = rows_of(p.node);
    let widths = column_widths(p.node, &rows, inner_w);
    let heights = row_heights(p.node, &rows, &widths);
    let total_w: f32 = widths.iter().sum();
    let total_h: f32 = heights.iter().sum();
    // Right to left, the columns hug the right edge, so the grid does too.
    let x0 = if is_rtl(p.node) { x0 + inner_w - total_w } else { x0 };
    let clip = clip_rect(p.clip);
    let color = DIVIDER_COLOR;
    let mut y = y0;
    for k in 0..=heights.len() {
        kit::fill_rounded(pixmap, Bounds { x: x0, y, w: total_w, h: LINE_W }, 0.0, color, 255, clip);
        if let Some(h) = heights.get(k) {
            y += h;
        }
    }
    let mut x = x0;
    for k in 0..=widths.len() {
        kit::fill_rounded(pixmap, Bounds { x, y: y0, w: LINE_W, h: total_h }, 0.0, color, 255, clip);
        if let Some(w) = widths.get(k) {
            x += w;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;

    fn text(label: &str) -> UiNode {
        UiNode::new("Text").with_label(label)
    }

    fn cells_of<'a>(placed: &'a [Placed<'_>]) -> Vec<&'a Placed<'a>> {
        placed.iter().filter(|p| p.node.kind == "Text").collect()
    }

    #[test]
    fn fixed_and_flex_columns_split_the_width() {
        let root = UiNode::new("Table")
            .prop("columnWidths", PropValue::Str("100,flex".into()))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("TableRow").child(text("a")).child(text("b")));
        let placed = layout(&root, 300.0, 300.0);
        let table = placed.iter().find(|p| p.node.kind == "Table").expect("table");
        let cells = cells_of(&placed);
        assert_eq!(cells[0].frame.x, table.frame.x);
        assert_eq!(cells[0].frame.w, 100.0);
        assert_eq!(cells[1].frame.x, table.frame.x + 100.0);
        assert_eq!(cells[1].frame.w, 200.0);
    }

    #[test]
    fn bare_cells_are_rows_of_one_and_rows_stack() {
        let root = UiNode::new("Table").prop("padding", PropValue::Int(0)).child(text("first")).child(text("second"));
        let placed = layout(&root, 300.0, 300.0);
        let cells = cells_of(&placed);
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0].frame.x, cells[1].frame.x);
        assert!(cells[1].frame.y >= cells[0].frame.y + cells[0].frame.h);
        let (_, h) = measure(&root, 300.0);
        assert!(h >= cells[0].frame.h + cells[1].frame.h);
    }

    #[test]
    fn rtl_puts_the_first_column_on_the_right() {
        let root = UiNode::new("Table")
            .prop("columnWidths", PropValue::Str("100,50".into()))
            .prop("textDirection", PropValue::Str("TextDirection.rtl".into()))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("TableRow").child(text("a")).child(text("b")));
        let placed = layout(&root, 300.0, 300.0);
        let cells = cells_of(&placed);
        assert_eq!(cells[0].frame.x, 200.0, "first column against the right edge");
        assert_eq!(cells[1].frame.x, 150.0);
    }

    #[test]
    fn directionality_gives_its_tables_rtl() {
        let table = UiNode::new("Table")
            .prop("columnWidths", PropValue::Str("100,50".into()))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("TableRow").child(text("a")).child(text("b")));
        let root = UiNode::new("Column")
            .prop("variant", PropValue::Str("directionality".into()))
            .prop("textDirection", PropValue::Str("rtl".into()))
            .prop("padding", PropValue::Int(0))
            .child(table);
        let bound = crate::lumex_native::prepare(&root, &BTreeMap::new(), &crate::lumex_native::View {
            width: 300.0,
            height: 300.0,
            insets: crate::lumex_native::Insets::NONE,
            scroll: (0.0, 0.0),
            scale: 1.0,
        });
        let placed = layout(&bound, 300.0, 300.0);
        assert_eq!(cells_of(&placed)[0].frame.x, 200.0);
    }

    #[test]
    fn baseline_cells_line_up_their_text() {
        let big = text("Big").prop("fontSize", PropValue::Int(32));
        let small = text("small");
        let root = UiNode::new("Table")
            .prop("defaultVerticalAlignment", PropValue::Str("baseline".into()))
            .prop("textBaseline", PropValue::Str("alphabetic".into()))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("TableRow").child(big).child(small));
        let placed = layout(&root, 300.0, 300.0);
        let cells = cells_of(&placed);
        let line = |p: &Placed| p.frame.y + first_baseline(p.node, p.frame.w).expect("text");
        assert!((line(cells[0]) - line(cells[1])).abs() < 0.01, "baselines line up");
        assert!(cells[1].frame.y > cells[0].frame.y, "the small text is pushed down");
    }

    #[test]
    fn a_cell_can_fill_its_row_or_override_the_default() {
        let tall = text("tall").prop("fontSize", PropValue::Int(40));
        let filled = UiNode::new("Container").prop("verticalAlignment", PropValue::Str("fill".into())).prop("padding", PropValue::Int(0));
        let bottom = text("b").prop("verticalAlignment", PropValue::Str("TableCellVerticalAlignment.bottom".into()));
        let root = UiNode::new("Table").prop("padding", PropValue::Int(0)).child(UiNode::new("TableRow").child(tall).child(filled).child(bottom));
        let placed = layout(&root, 300.0, 300.0);
        let row_h = placed.iter().find(|p| p.node.label == "tall").expect("tall").frame.h;
        let fill = placed.iter().find(|p| p.node.kind == "Container").expect("fill");
        assert_eq!(fill.frame.h, row_h);
        let b = placed.iter().find(|p| p.node.label == "b").expect("bottom");
        assert!((b.frame.y + b.frame.h - row_h).abs() < 0.01, "sits on the row's bottom");
    }

    #[test]
    fn percentage_columns_take_their_share_of_the_table() {
        let root = UiNode::new("Table")
            .prop("columnWidths", PropValue::Str("25%,flex".into()))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("TableRow").child(text("a")).child(text("b")));
        let placed = layout(&root, 400.0, 300.0);
        let cells = cells_of(&placed);
        assert_eq!(cells[0].frame.w, 100.0);
        assert_eq!(cells[1].frame.w, 300.0);
    }
}
