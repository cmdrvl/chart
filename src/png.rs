use crate::{
    data::hash,
    refusal::*,
    render::{BOLD, REGULAR},
};
use cmdrvl_core::hash::{Algorithm, hash_bytes, parse_prefixed};
use resvg::{tiny_skia, usvg};
use serde_json::Value;
use std::io::Cursor;
pub const KEYWORD: &str = "cmdrvl.chart.v0";
pub fn encode(svg: &str, mut meta: Value) -> Result<Vec<u8>> {
    let mut opts = usvg::Options {
        font_family: "Source Sans 3".into(),
        ..Default::default()
    };
    opts.fontdb_mut().load_font_data(REGULAR.to_vec());
    opts.fontdb_mut().load_font_data(BOLD.to_vec());
    // The font database already owns the exact faces embedded for SVG viewers.
    let raster_svg = svg.replacen(crate::render::font_style(), "", 1);
    let tree = usvg::Tree::from_data(raster_svg.as_bytes(), &opts).map_err(|e| err(SVG, e))?;
    let size = tree.size().to_int_size();
    let (w, h) = (size.width() * 2, size.height() * 2);
    let mut map =
        tiny_skia::Pixmap::new(w, h).ok_or_else(|| err(PNG, "Canvas allocation failed"))?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(2., 2.),
        &mut map.as_mut(),
    );
    meta["schema"] = "cmdrvl.chart.png_meta.v0".into();
    meta["svg_hash"] = hash(svg.as_bytes()).into();
    meta["pixel_hash"] = hash_bytes(Algorithm::Blake3, map.data()).into();
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_filter(png::FilterType::Paeth);
        let mut writer = encoder.write_header().map_err(|e| err(PNG, e))?;
        writer
            .write_image_data(map.data())
            .map_err(|e| err(PNG, e))?;
        writer
            .write_text_chunk(&png::text_metadata::ITXtChunk::new(
                KEYWORD,
                meta.to_string(),
            ))
            .map_err(|e| err(PNG, e))?;
        writer.finish().map_err(|e| err(PNG, e))?;
    }
    Ok(bytes)
}
pub fn inspect(bytes: &[u8]) -> Result<Option<Value>> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(err(PNG, "Invalid PNG signature"));
    }
    let mut rest = &bytes[8..];
    loop {
        let len = rest.get(..4).ok_or_else(|| err(PNG, "Missing IEND"))?;
        let n = u32::from_be_bytes(len.try_into().unwrap()) as usize;
        let chunk = rest
            .get(4..8 + n)
            .ok_or_else(|| err(PNG, "Truncated chunk"))?;
        let crc = rest
            .get(8 + n..12 + n)
            .ok_or_else(|| err(PNG, "Missing CRC"))?;
        if crc32fast::hash(chunk).to_be_bytes() != crc {
            return Err(err(PNG, "PNG chunk CRC mismatch"));
        }
        rest = &rest[12 + n..];
        if &chunk[..4] == b"IEND" {
            if n != 0 || !rest.is_empty() {
                return Err(err(PNG, "Invalid PNG end"));
            }
            break;
        }
    }
    let mut reader = png::Decoder::new(Cursor::new(bytes))
        .read_info()
        .map_err(|e| err(PNG, e))?;
    if reader.output_buffer_size() > 64 * 1024 * 1024 {
        return Err(err(PNG, "Image exceeds decode budget"));
    }
    let mut pixels = vec![0; reader.output_buffer_size()];
    let out = reader.next_frame(&mut pixels).map_err(|e| err(PNG, e))?;
    reader.finish().map_err(|e| err(PNG, e))?;
    let mut tags = reader
        .info()
        .utf8_text
        .iter()
        .filter(|t| t.keyword == KEYWORD);
    let Some(tag) = tags.next() else {
        return Ok(None);
    };
    if tags.next().is_some() {
        return Err(err(PNG, "Duplicate chart metadata"));
    }
    let meta: Value =
        serde_json::from_str(&tag.get_text().map_err(|e| err(PNG, e))?).map_err(|e| err(PNG, e))?;
    if meta["schema"] != "cmdrvl.chart.png_meta.v0"
        || !["spec_hash", "data_hash", "svg_hash"].iter().all(|k| {
            meta[k]
                .as_str()
                .and_then(|s| s.strip_prefix("sha256:"))
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        })
    {
        return Err(err(PNG, "Malformed chart provenance"));
    }
    let digest = meta["pixel_hash"]
        .as_str()
        .ok_or_else(|| err(PNG, "Missing pixel digest"))?;
    let (algorithm, _) = parse_prefixed(digest).map_err(|e| err(PNG, e))?;
    if digest != hash_bytes(algorithm, &pixels[..out.buffer_size()]) {
        return Err(err(PNG, "Pixel digest mismatch"));
    }
    Ok(Some(meta))
}
