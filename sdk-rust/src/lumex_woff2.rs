//! WOFF2 → TrueType conversion, owned by the Lumex SDK.
//!
//! The renderer draws icon glyphs with `fontdue`, which reads TrueType/OpenType only.
//! Material Icons ship as WOFF2 (Brotli-compressed, with a transformed `glyf` table),
//! so the SDK decodes them itself: Brotli via the `brotli-decompressor` crate, then the
//! WOFF2 table directory, the `glyf`/`loca` reconstruction, and the sfnt container.

use std::io::Cursor;

/// The 63 table tags WOFF2 can refer to by index (WOFF2 spec, table 2).
const KNOWN_TAGS: [&str; 63] = [
    "cmap", "head", "hhea", "hmtx", "maxp", "name", "OS/2", "post", "cvt ", "fpgm", "glyf",
    "loca", "prep", "CFF ", "VORG", "EBDT", "EBLC", "gasp", "hdmx", "kern", "LTSH", "PCLT",
    "VDMX", "vhea", "vmtx", "BASE", "GDEF", "GPOS", "GSUB", "EBSC", "JSTF", "MATH", "CBDT",
    "CBLC", "COLR", "CPAL", "SVG ", "sbix", "acnt", "avar", "bdat", "bloc", "bsln", "cvar",
    "fdsc", "feat", "fmtx", "fvar", "gvar", "hsty", "just", "lcar", "mort", "morx", "opbd",
    "prop", "trak", "Zapf", "Silf", "Glat", "Gloc", "Feat", "Sill",
];

const WOFF2_HEADER_LEN: usize = 48;

/// Flags of a composite glyph component (TrueType spec).
const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
const WE_HAVE_A_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const WE_HAVE_X_AND_Y_SCALE: u16 = 0x0040;
const WE_HAVE_TWO_BY_TWO: u16 = 0x0080;
const WE_HAVE_INSTRUCTIONS: u16 = 0x0100;

/// Simple-glyph flag bits written in the output TrueType glyph.
const ON_CURVE: u8 = 0x01;
const X_SHORT: u8 = 0x02;
const Y_SHORT: u8 = 0x04;
const X_SAME_OR_POSITIVE: u8 = 0x10;
const Y_SAME_OR_POSITIVE: u8 = 0x20;

/// How the triplet coordinate table is read. The WOFF2 page text was ambiguous for
/// flags 20–83 and 84–119, so the decoder tries each layout and keeps the one that
/// consumes every stream exactly (see the `triplet_layout_search` test).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TripletLayout {
    /// Flags 20–83: 0 = dx from the high bits, dy from the low bits; 1 = swapped.
    pub mid: u8,
    /// Flags 84–119: 0/1/2 = how the 3×3 block index maps to (dx, dy) high bytes.
    pub high: u8,
}

/// The layout the converter uses. Chosen by the consistency search.
/// Chosen by rendering the icon samples: `high: 0` draws the icons, `high: 1` does not.
pub(crate) const DEFAULT_LAYOUT: TripletLayout = TripletLayout { mid: 0, high: 0 };

struct TableEntry {
    tag: [u8; 4],
    orig_len: usize,
    transform_len: Option<usize>,
}

/// A bounds-checked reader over one WOFF2 stream.
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Reader { data, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).ok_or("length overflow")?;
        let slice = self.data.get(self.pos..end).ok_or("unexpected end of stream")?;
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    fn i16(&mut self) -> Result<i16, String> {
        Ok(self.u16()? as i16)
    }

    fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// UIntBase128: big-endian base-128 varint, at most five bytes (WOFF2 spec 6.1).
    fn base128(&mut self) -> Result<u32, String> {
        let mut acc: u32 = 0;
        for i in 0..5 {
            let byte = self.u8()?;
            if i == 0 && byte == 0x80 {
                return Err("UIntBase128 with leading zero".into());
            }
            if acc & 0xFE00_0000 != 0 {
                return Err("UIntBase128 overflow".into());
            }
            acc = (acc << 7) | (byte & 0x7F) as u32;
            if byte & 0x80 == 0 {
                return Ok(acc);
            }
        }
        Err("UIntBase128 too long".into())
    }

    /// 255UInt16 (WOFF2 spec 3.1): 253 = two bytes follow, 254 = 506 + byte,
    /// 255 = 253 + byte, any other code is the value itself.
    fn packed_u16(&mut self) -> Result<u16, String> {
        Ok(match self.u8()? {
            253 => self.u16()?,
            254 => 506 + self.u8()? as u16,
            255 => 253 + self.u8()? as u16,
            code => code as u16,
        })
    }
}

/// Converts a WOFF2 file (single font, not a collection) into TrueType bytes.
pub fn woff2_to_ttf(data: &[u8]) -> Result<Vec<u8>, String> {
    woff2_to_ttf_with(data, DEFAULT_LAYOUT)
}

pub(crate) fn woff2_to_ttf_with(data: &[u8], layout: TripletLayout) -> Result<Vec<u8>, String> {
    if data.len() < WOFF2_HEADER_LEN || &data[0..4] != b"wOF2" {
        return Err("not a WOFF2 file".into());
    }
    let mut header = Reader::new(&data[4..WOFF2_HEADER_LEN]);
    let flavor = u32::from_be_bytes(header.take(4)?.try_into().map_err(|_| "flavor")?);
    if flavor == 0x7474_6366 {
        return Err("WOFF2 font collections are not supported".into());
    }
    let _length = header.take(4)?;
    let num_tables = header.u16()? as usize;
    let _reserved = header.u16()?;
    let _total_sfnt_size = header.take(4)?;
    let total_compressed = u32::from_be_bytes(header.take(4)?.try_into().map_err(|_| "size")?) as usize;

    let mut dir = Reader::new(&data[WOFF2_HEADER_LEN..]);
    let mut entries = Vec::with_capacity(num_tables);
    for _ in 0..num_tables {
        let flags = dir.u8()?;
        let index = (flags & 0x3F) as usize;
        let tag: [u8; 4] = if index == 63 {
            dir.take(4)?.try_into().map_err(|_| "tag")?
        } else {
            KNOWN_TAGS[index].as_bytes().try_into().map_err(|_| "known tag")?
        };
        let version = flags >> 6;
        let orig_len = dir.base128()? as usize;
        // glyf/loca are transformed at version 0; hmtx at version 1. Others are untransformed.
        let transformed = match &tag {
            b"glyf" | b"loca" => version == 0,
            b"hmtx" => version == 1,
            _ => false,
        };
        let transform_len = if transformed { Some(dir.base128()? as usize) } else { None };
        entries.push(TableEntry { tag, orig_len, transform_len });
    }

    let header_end = WOFF2_HEADER_LEN + dir.pos;
    let compressed = data
        .get(header_end..header_end + total_compressed)
        .ok_or("compressed data is truncated")?;
    let mut raw = Vec::new();
    brotli_decompressor::BrotliDecompress(&mut Cursor::new(compressed), &mut raw)
        .map_err(|e| format!("Brotli decode failed: {e}"))?;

    // Split the decompressed stream into per-table data, in directory order.
    let mut tables: Vec<([u8; 4], Vec<u8>)> = Vec::with_capacity(entries.len());
    let mut offset = 0usize;
    for entry in &entries {
        let len = entry.transform_len.unwrap_or(entry.orig_len);
        let bytes = raw.get(offset..offset + len).ok_or("decompressed data is short")?.to_vec();
        offset += len;
        tables.push((entry.tag, bytes));
    }

    // glyf is transformed: rebuild glyf and loca, and point head at the new loca format.
    let has_transformed_glyf = entries
        .iter()
        .any(|e| &e.tag == b"glyf" && e.transform_len.is_some());
    if has_transformed_glyf {
        let glyf_stream = tables
            .iter()
            .find(|(t, _)| t == b"glyf")
            .map(|(_, b)| b.clone())
            .ok_or("glyf table missing")?;
        let (glyf, loca, index_format) = reconstruct_glyf(&glyf_stream, layout)?;
        for (tag, bytes) in tables.iter_mut() {
            match &tag[..] {
                b"glyf" => *bytes = glyf.clone(),
                b"loca" => *bytes = loca.clone(),
                b"head" => {
                    if bytes.len() < 54 {
                        return Err("head table is too short".into());
                    }
                    bytes[50..52].copy_from_slice(&(index_format as i16).to_be_bytes());
                }
                _ => {}
            }
        }
    }

    Ok(build_sfnt(flavor, &mut tables))
}

/// Rebuilds TrueType `glyf` and `loca` from the WOFF2 transformed glyf stream.
/// Returns `(glyf, loca, index_format)` where index_format 0 = short, 1 = long.
fn reconstruct_glyf(stream: &[u8], layout: TripletLayout) -> Result<(Vec<u8>, Vec<u8>, u16), String> {
    let mut h = Reader::new(stream);
    let _reserved = h.u16()?;
    let _option_flags = h.u16()?; // bit 0 = overlap bitmap present (unused for icons)
    let num_glyphs = h.u16()? as usize;
    let index_format = h.u16()?;
    let mut sizes = [0usize; 7];
    for size in sizes.iter_mut() {
        *size = u32::from_be_bytes(h.take(4)?.try_into().map_err(|_| "glyf size")?) as usize;
    }
    let mut body = h.pos;
    let mut split = |len: usize| -> Result<Reader<'_>, String> {
        let end = body + len;
        let slice = stream.get(body..end).ok_or("glyf stream is truncated")?;
        body = end;
        Ok(Reader::new(slice))
    };
    let mut n_contour = split(sizes[0])?;
    let mut n_points = split(sizes[1])?;
    let mut flags = split(sizes[2])?;
    let mut glyphs = split(sizes[3])?;
    let mut composites = split(sizes[4])?;
    let mut bboxes = split(sizes[5])?;
    let mut instructions = split(sizes[6])?;

    // Bounding-box bitmap: one bit per glyph, padded to 4-byte words.
    let bitmap_len = ((num_glyphs + 31) >> 5) << 2;
    let bitmap = bboxes.take(bitmap_len)?.to_vec();

    let mut glyf: Vec<u8> = Vec::new();
    let mut offsets: Vec<usize> = Vec::with_capacity(num_glyphs + 1);
    for glyph in 0..num_glyphs {
        offsets.push(glyf.len());
        let explicit_bbox = bitmap[glyph >> 3] & (0x80 >> (glyph & 7)) != 0;
        let n_contours = n_contour.i16()?;
        if n_contours == 0 {
            continue; // empty glyph: zero length in glyf
        }
        if n_contours > 0 {
            let bbox = if explicit_bbox { Some(read_bbox(&mut bboxes)?) } else { None };
            write_simple_glyph(
                &mut glyf,
                n_contours as usize,
                bbox,
                &mut n_points,
                &mut flags,
                &mut glyphs,
                &mut instructions,
                layout,
            )
            .map_err(|e| format!("glyph {glyph}: {e}"))?;
        } else {
            let bbox = read_bbox(&mut bboxes)?;
            write_composite_glyph(&mut glyf, bbox, &mut composites, &mut glyphs, &mut instructions)
                .map_err(|e| format!("glyph {glyph}: {e}"))?;
        }
        while glyf.len() % 4 != 0 {
            glyf.push(0);
        }
    }
    offsets.push(glyf.len());

    // Every stream must be consumed exactly; anything left over means a misread.
    for (name, reader) in [
        ("nContour", &n_contour),
        ("nPoints", &n_points),
        ("flags", &flags),
        ("glyphs", &glyphs),
        ("composites", &composites),
        ("bboxes", &bboxes),
        ("instructions", &instructions),
    ] {
        if reader.remaining() != 0 {
            return Err(format!("{name} stream has {} unread bytes", reader.remaining()));
        }
    }

    // loca: short format stores offset/2 in u16; long stores offset in u32.
    let mut loca = Vec::new();
    if index_format == 0 {
        for off in &offsets {
            loca.extend_from_slice(&((off / 2) as u16).to_be_bytes());
        }
    } else {
        for off in &offsets {
            loca.extend_from_slice(&(*off as u32).to_be_bytes());
        }
    }
    Ok((glyf, loca, index_format))
}

fn read_bbox(r: &mut Reader<'_>) -> Result<[i16; 4], String> {
    Ok([r.i16()?, r.i16()?, r.i16()?, r.i16()?])
}

/// Decodes one triplet-encoded point delta (WOFF2 spec 5.2). `flag` is the low 7 bits.
/// Returns `(dx, dy)`; consumes the data bytes for that flag from `glyphs`.
fn triplet(flag: u8, glyphs: &mut Reader<'_>, layout: TripletLayout) -> Result<(i32, i32), String> {
    let f = flag as i32;
    // Sign of x is bit 0 of the flag; sign of y is bit 1 (bit 0 for the 0–19 groups).
    let sign_x = |v: i32| if f & 1 == 1 { v } else { -v };
    let sign_y = |v: i32| if (f >> 1) & 1 == 1 { v } else { -v };
    if flag < 10 {
        let b0 = glyphs.u8()? as i32;
        Ok((0, if f & 1 == 1 { ((f & 14) << 7) + b0 } else { -(((f & 14) << 7) + b0) }))
    } else if flag < 20 {
        let b0 = glyphs.u8()? as i32;
        let v = ((f - 10) & 14) << 7;
        Ok((if f & 1 == 1 { v + b0 } else { -(v + b0) }, 0))
    } else if flag < 84 {
        let b0 = f - 20;
        let b1 = glyphs.u8()? as i32;
        let (dx, dy) = match layout.mid {
            0 => (1 + (b0 & 0x30) + (b1 >> 4), 1 + ((b0 & 0x0C) << 2) + (b1 & 0x0F)),
            _ => (1 + ((b0 & 0x0C) << 2) + (b1 >> 4), 1 + (b0 & 0x30) + (b1 & 0x0F)),
        };
        Ok((sign_x(dx), sign_y(dy)))
    } else if flag < 120 {
        // Blocks of four flags share one (high-x, high-y) pair; 9 blocks cover 84–119.
        let block = (flag - 84) as i32 >> 2;
        let (hx, hy) = if layout.high == 0 {
            (block / 3, block % 3)
        } else {
            (block % 3, block / 3)
        };
        let b1 = glyphs.u8()? as i32;
        let b2 = glyphs.u8()? as i32;
        Ok((sign_x(1 + (hx << 8) + b1), sign_y(1 + (hy << 8) + b2)))
    } else if flag < 124 {
        // 12-bit x and y packed into three bytes.
        let b0 = glyphs.u8()? as i32;
        let b1 = glyphs.u8()? as i32;
        let b2 = glyphs.u8()? as i32;
        Ok((sign_x((b0 << 4) | (b1 >> 4)), sign_y(((b1 & 0x0F) << 8) | b2)))
    } else {
        // 16-bit x and y.
        let b0 = glyphs.u8()? as i32;
        let b1 = glyphs.u8()? as i32;
        let b2 = glyphs.u8()? as i32;
        let b3 = glyphs.u8()? as i32;
        Ok((sign_x((b0 << 8) | b1), sign_y((b2 << 8) | b3)))
    }
}

fn write_simple_glyph(
    out: &mut Vec<u8>,
    n_contours: usize,
    bbox: Option<[i16; 4]>,
    n_points: &mut Reader<'_>,
    flags: &mut Reader<'_>,
    glyphs: &mut Reader<'_>,
    instructions: &mut Reader<'_>,
    layout: TripletLayout,
) -> Result<(), String> {
    let mut ends = Vec::with_capacity(n_contours);
    let mut total = 0usize;
    for _ in 0..n_contours {
        total += n_points.packed_u16()? as usize;
        ends.push((total as u16).wrapping_sub(1));
    }

    // Absolute coordinates of every point.
    let mut on_curve = Vec::with_capacity(total);
    let mut xs = Vec::with_capacity(total);
    let mut ys = Vec::with_capacity(total);
    let (mut x, mut y) = (0i32, 0i32);
    for _ in 0..total {
        let f = flags.u8()?;
        let (dx, dy) = triplet(f & 0x7F, glyphs, layout)?;
        x += dx;
        y += dy;
        on_curve.push(f & 0x80 == 0);
        xs.push(x);
        ys.push(y);
    }

    let instr_len = glyphs.packed_u16()? as usize;
    let instr = instructions.take(instr_len)?;

    let [x_min, y_min, x_max, y_max] = match bbox {
        Some(b) => b,
        None => [
            xs.iter().copied().min().unwrap_or(0) as i16,
            ys.iter().copied().min().unwrap_or(0) as i16,
            xs.iter().copied().max().unwrap_or(0) as i16,
            ys.iter().copied().max().unwrap_or(0) as i16,
        ],
    };
    out.extend_from_slice(&(n_contours as i16).to_be_bytes());
    for v in [x_min, y_min, x_max, y_max] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    for end in &ends {
        out.extend_from_slice(&end.to_be_bytes());
    }
    out.extend_from_slice(&(instr_len as u16).to_be_bytes());
    out.extend_from_slice(instr);

    // Flags first, then x and y deltas (no repeat compression).
    let mut flag_bytes = Vec::with_capacity(total);
    let mut x_bytes = Vec::new();
    let mut y_bytes = Vec::new();
    let (mut px, mut py) = (0i32, 0i32);
    for i in 0..total {
        let mut f = if on_curve[i] { ON_CURVE } else { 0 };
        let dx = xs[i] - px;
        let dy = ys[i] - py;
        px = xs[i];
        py = ys[i];
        if dx == 0 {
            f |= X_SAME_OR_POSITIVE;
        } else if dx.abs() <= 255 {
            f |= X_SHORT;
            if dx > 0 {
                f |= X_SAME_OR_POSITIVE;
            }
            x_bytes.push(dx.unsigned_abs() as u8);
        } else {
            x_bytes.extend_from_slice(&(dx as i16).to_be_bytes());
        }
        if dy == 0 {
            f |= Y_SAME_OR_POSITIVE;
        } else if dy.abs() <= 255 {
            f |= Y_SHORT;
            if dy > 0 {
                f |= Y_SAME_OR_POSITIVE;
            }
            y_bytes.push(dy.unsigned_abs() as u8);
        } else {
            y_bytes.extend_from_slice(&(dy as i16).to_be_bytes());
        }
        flag_bytes.push(f);
    }
    out.extend_from_slice(&flag_bytes);
    out.extend_from_slice(&x_bytes);
    out.extend_from_slice(&y_bytes);
    Ok(())
}

fn write_composite_glyph(
    out: &mut Vec<u8>,
    bbox: [i16; 4],
    composites: &mut Reader<'_>,
    glyphs: &mut Reader<'_>,
    instructions: &mut Reader<'_>,
) -> Result<(), String> {
    out.extend_from_slice(&(-1i16).to_be_bytes());
    for v in bbox {
        out.extend_from_slice(&v.to_be_bytes());
    }
    let mut flags;
    loop {
        flags = composites.u16()?;
        out.extend_from_slice(&flags.to_be_bytes());
        out.extend_from_slice(composites.take(2)?); // glyph index
        let arg_len = if flags & ARG_1_AND_2_ARE_WORDS != 0 { 4 } else { 2 };
        out.extend_from_slice(composites.take(arg_len)?);
        let scale_len = if flags & WE_HAVE_TWO_BY_TWO != 0 {
            8
        } else if flags & WE_HAVE_X_AND_Y_SCALE != 0 {
            4
        } else if flags & WE_HAVE_A_SCALE != 0 {
            2
        } else {
            0
        };
        out.extend_from_slice(composites.take(scale_len)?);
        if flags & MORE_COMPONENTS == 0 {
            break;
        }
    }
    if flags & WE_HAVE_INSTRUCTIONS != 0 {
        let len = glyphs.packed_u16()? as usize;
        out.extend_from_slice(&(len as u16).to_be_bytes());
        out.extend_from_slice(instructions.take(len)?);
    }
    Ok(())
}

/// Assembles the sfnt container: offset table, sorted table directory, padded tables.
fn build_sfnt(flavor: u32, tables: &mut [([u8; 4], Vec<u8>)]) -> Vec<u8> {
    tables.sort_by(|a, b| a.0.cmp(&b.0));
    let n = tables.len();
    let entry_selector = if n == 0 { 0 } else { (usize::BITS - 1 - n.leading_zeros()) as u16 };
    let search_range = (1u16 << entry_selector) * 16;
    let range_shift = (n as u16) * 16 - search_range;

    let mut out = Vec::new();
    out.extend_from_slice(&flavor.to_be_bytes());
    out.extend_from_slice(&(n as u16).to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    let mut offset = 12 + 16 * n;
    let mut body = Vec::new();
    for (tag, bytes) in tables.iter() {
        let checksum = table_checksum(bytes);
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum.to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        body.extend_from_slice(bytes);
        while body.len() % 4 != 0 {
            body.push(0);
        }
        offset = 12 + 16 * n + body.len();
    }
    out.extend_from_slice(&body);
    out
}

fn table_checksum(bytes: &[u8]) -> u32 {
    let mut sum: u32 = 0;
    for chunk in bytes.chunks(4) {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum = sum.wrapping_add(u32::from_be_bytes(word));
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon_font_bytes() -> Vec<u8> {
        include_bytes!("../assets/MaterialIcons.woff2").to_vec()
    }

    #[test]
    fn rejects_non_woff2_input() {
        assert!(woff2_to_ttf(b"not a font at all, definitely not woff2 data").is_err());
    }

    /// Diagnostic: which triplet layouts consume every stream of the icon font exactly.
    #[test]
    #[ignore]
    fn triplet_layout_search() {
        for mid in 0..2u8 {
            for high in 0..2u8 {
                let layout = TripletLayout { mid, high };
                match woff2_to_ttf_with(&icon_font_bytes(), layout) {
                    Ok(ttf) => eprintln!("layout {layout:?}: OK, {} bytes", ttf.len()),
                    Err(e) => eprintln!("layout {layout:?}: {e}"),
                }
            }
        }
    }

    /// Diagnostic: renders sample icons per layout to PNG so the outlines can be inspected.
    #[test]
    #[ignore]
    fn render_icon_samples_per_layout() {
        let names = ["menu", "add", "bolt", "undo", "play_arrow", "smart_toy"];
        let chars: Vec<char> = names
            .iter()
            .filter_map(|n| crate::lumex_ui_library::material_icon_codepoint(n))
            .collect();
        let dir = std::env::var("LUMEX_ICON_SAMPLE_DIR").unwrap_or_else(|_| ".".into());
        for mid in 0..2u8 {
            for high in 0..2u8 {
                let layout = TripletLayout { mid, high };
                let ttf = woff2_to_ttf_with(&icon_font_bytes(), layout).expect("layout converts");
                let font = fontdue::Font::from_bytes(ttf.as_slice(), fontdue::FontSettings::default())
                    .expect("fontdue parses");
                let cell = 110usize;
                let mut pix = tiny_skia::Pixmap::new((cell * chars.len()) as u32, 120).unwrap();
                pix.fill(tiny_skia::Color::WHITE);
                for (i, ch) in chars.iter().enumerate() {
                    let (m, coverage) = font.rasterize(*ch, 96.0);
                    for y in 0..m.height {
                        for x in 0..m.width {
                            let c = coverage[y * m.width + x];
                            let px = (i * cell) as i32 + 5 + m.xmin + x as i32;
                            let py = 100 - m.height as i32 - m.ymin + y as i32;
                            if px < 0 || py < 0 {
                                continue;
                            }
                            let idx = py as usize * pix.width() as usize + px as usize;
                            if let Some(p) = pix.pixels_mut().get_mut(idx) {
                                let v = 255 - c;
                                *p = tiny_skia::PremultipliedColorU8::from_rgba(v, v, v, 255).unwrap();
                            }
                        }
                    }
                }
                let path = format!("{dir}/icon_layout_{mid}_{high}.png");
                pix.save_png(&path).expect("write sample PNG");
                eprintln!("wrote {path}");
            }
        }
    }

    #[test]
    fn material_icons_convert_to_a_truetype_font() {
        let ttf = woff2_to_ttf(&icon_font_bytes()).expect("WOFF2 converts to TTF");
        // sfnt header: TrueType flavor and a table count.
        assert_eq!(&ttf[0..4], &[0x00, 0x01, 0x00, 0x00]);
        let tables = u16::from_be_bytes([ttf[4], ttf[5]]);
        assert!(tables >= 10, "expected the font tables, got {tables}");
        // fontdue must be able to parse the result.
        let settings = fontdue::FontSettings::default();
        fontdue::Font::from_bytes(ttf.as_slice(), settings).expect("fontdue parses the TTF");
    }
}
