//! Dynamic dense colored ASCII cinema engine fed by live public APIs of iconic
//! movies, TV series, and anime scenes.
//!
//! Fetches real animated GIFs (keyless) from:
//! - Internet Archive (`archive.org`) — iconic films, movie trailers, classic TV series & anime
//! - `nekos.best` — curated animated anime scene cuts with exact anime titles
//! - `otakugifs.xyz` — animated anime reaction/action cuts
//!
//! Each GIF is decoded into RGBA frames, aspect-cropped to a widescreen grid (`112 × 26`) and
//! area-averaged per cell. Brightness is normalized once for the whole scene (per-frame
//! stretching made scenes flicker), luminance picks a glyph from a short, evenly weighted ramp,
//! strong contours get directional glyphs (`|`, `/`, `-`, `\`) so shapes read clearly, and colors keep
//! their hue while following the normalized brightness. Colors are run-length encoded
//! (`0xRRGGBB`) so every frame renders with few highlight runs.

use std::io::Cursor;
use std::ops::Range;

use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, RgbaImage};
use serde_json::Value;

use crate::error::{Error, Result};
use crate::http::Http;

pub const COLS: usize = 112;
pub const ROWS: usize = 26;
const MAX_FRAMES: usize = 48;
const MAX_GIF_BYTES: u64 = 4 * 1024 * 1024;
const MAX_JSON_BYTES: u64 = 512 * 1024;

/// Luminance ramp from darkest (`' '`) to brightest (`'@'`). Few, evenly spaced densities read
/// as a picture; long ramps mostly add noise at this resolution.
const RAMP: &[u8] = b" .:;+*?%S#@";
/// Monospace cell width / height assumed when cropping (the banner sizes its lines to match).
const CELL_ASPECT: f32 = 0.56;
/// Samples per cell side (area average instead of a few point samples: less aliasing).
const SAMPLES: u32 = 4;
/// Gamma applied to normalized luminance: > 1 keeps busy mid-tone backgrounds sparse.
const GAMMA: f32 = 1.1;
/// Normalized luminance below which a cell stays blank.
const BLANK_BELOW: f32 = 0.03;
/// Sobel magnitude (on normalized luminance) above which a cell becomes a contour glyph.
const EDGE_THRESHOLD: f32 = 2.2;

/// Curated iconic Movies, TV Series, and Anime queries on Internet Archive (`mediatype:movies`).
const ARCHIVE_QUERIES: &[(&str, &str)] = &[
    ("title:\"The Matrix\" AND mediatype:movies", "The Matrix"),
    (
        "title:\"Blade Runner\" AND mediatype:movies",
        "Blade Runner",
    ),
    ("title:\"Star Wars\" AND mediatype:movies", "Star Wars"),
    (
        "title:\"Breaking Bad\" AND mediatype:movies",
        "Breaking Bad",
    ),
    (
        "title:\"Cowboy Bebop\" AND mediatype:movies",
        "Cowboy Bebop",
    ),
    ("title:\"Metropolis\" AND mediatype:movies", "Metropolis"),
    ("title:\"Terminator\" AND mediatype:movies", "Terminator"),
    ("title:\"Dune\" AND mediatype:movies", "Dune"),
    (
        "title:\"Lord of the Rings\" AND mediatype:movies",
        "Lord of the Rings",
    ),
    ("title:\"Batman\" AND mediatype:movies", "Batman"),
    ("title:\"Godzilla\" AND mediatype:movies", "Godzilla"),
    (
        "title:\"Jurassic Park\" AND mediatype:movies",
        "Jurassic Park",
    ),
    (
        "title:\"Back to the Future\" AND mediatype:movies",
        "Back to the Future",
    ),
    (
        "title:\"Spirited Away\" AND mediatype:movies",
        "Spirited Away",
    ),
    (
        "title:\"Ghost in the Shell\" AND mediatype:movies",
        "Ghost in the Shell",
    ),
    ("title:\"Akira\" AND mediatype:movies", "Akira"),
    ("title:\"Nosferatu\" AND mediatype:movies", "Nosferatu"),
    (
        "title:\"Flash Gordon\" AND mediatype:movies",
        "Flash Gordon",
    ),
    ("collection:movie_trailers", "Cinema Trailers"),
    ("collection:classic_tv", "Classic TV"),
    ("collection:feature_films", "Classic Cinema"),
    ("collection:SciFi_Horror", "Sci-Fi Cinema"),
];

/// Safe, dynamic animated anime categories on `nekos.best`.
const NEKOS_CATEGORIES: &[&str] = &[
    "dance", "kick", "shoot", "run", "stare", "smile", "think", "laugh", "wave", "lurk", "nod",
    "smug", "wink", "sip", "clap", "yeet", "highfive", "bored", "sleep", "facepalm", "shrug",
    "thumbsup", "happy", "punch",
];

/// Safe, dynamic animated anime reactions on `otakugifs.xyz`.
const OTAKU_REACTIONS: &[&str] = &[
    "cool",
    "dance",
    "evillaugh",
    "headbang",
    "punch",
    "run",
    "smug",
    "stare",
    "think",
    "wink",
    "celebrate",
    "cheers",
    "clap",
    "laugh",
    "mad",
    "shrug",
    "yes",
    "wave",
    "thumbsup",
    "happy",
];

/// One dense ASCII line with run-length merged `0xRRGGBB` color spans.
#[derive(Debug, Clone)]
pub struct AsciiLine {
    pub text: String,
    pub spans: Vec<(Range<usize>, u32)>,
}

/// One decoded animation frame.
#[derive(Debug, Clone)]
pub struct AsciiFrame {
    pub lines: Vec<AsciiLine>,
    pub delay_ms: u32,
}

/// A complete dense ASCII animation loaded from a live API.
#[derive(Debug, Clone)]
pub struct AsciiScene {
    pub title: String,
    pub category: &'static str,
    pub source: &'static str,
    pub frames: Vec<AsciiFrame>,
}

impl AsciiScene {
    /// Total loop duration in milliseconds (clamped to keep playback smooth).
    pub fn total_duration_ms(&self) -> u64 {
        let sum: u64 = self.frames.iter().map(|f| u64::from(f.delay_ms)).sum();
        sum.clamp(900, 14_000)
    }

    /// Frame index corresponding to a normalized animation progress `delta` in `[0.0, 1.0]`.
    pub fn frame_at(&self, delta: f32) -> &AsciiFrame {
        let total: u64 = self
            .frames
            .iter()
            .map(|f| u64::from(f.delay_ms))
            .sum::<u64>()
            .max(1);
        let target = ((delta.clamp(0.0, 0.9999) as f64) * (total as f64)) as u64;
        let mut acc = 0u64;
        for frame in &self.frames {
            acc += u64::from(frame.delay_ms);
            if target < acc {
                return frame;
            }
        }
        self.frames.last().expect("scene has at least one frame")
    }
}

/// Deterministic fast mixer (splitmix64) so consecutive seeds jump across completely different APIs & scenes.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn url_encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn url_encode_path_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

/// Fetches a fresh random iconic Movie, TV Series, or Anime GIF from live public APIs
/// and converts it into a dense full-color ASCII animation.
pub fn fetch_random_scene(http: &Http, seed: u64) -> Result<AsciiScene> {
    let r = mix(seed);
    // Rotate across all 3 live APIs: ~45% Movies/Series (archive.org), ~40% Anime (nekos.best), ~15% Anime (otakugifs)
    let order: [u8; 3] = match r % 20 {
        0..=8 => [0, 1, 2],
        9..=16 => [1, 0, 2],
        _ => [2, 1, 0],
    };
    let mut last_err = Error::Invalid("No ASCII cinema source succeeded".to_string());
    for (attempt, provider) in order.iter().enumerate() {
        let s = mix(r ^ ((attempt as u64 + 1) * 0x517C_C1B7_2722_0A95));
        let res = match provider {
            0 => fetch_archive_cinema(http, s),
            1 => fetch_nekos_anime(http, s),
            _ => fetch_otaku_anime(http, s),
        };
        match res {
            Ok(scene) => return Ok(scene),
            Err(err) => last_err = err,
        }
    }
    Err(last_err)
}

fn fetch_nekos_anime(http: &Http, seed: u64) -> Result<AsciiScene> {
    let cat = NEKOS_CATEGORIES[(seed as usize) % NEKOS_CATEGORIES.len()];
    let url = format!("https://nekos.best/api/v2/{cat}?amount=5");
    let resp =
        http.get_uncached_limited(&url, &[("Accept", "application/json")], MAX_JSON_BYTES)?;
    let json = resp.json()?;
    let results = json
        .get("results")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| Error::Invalid("nekos.best returned no results".to_string()))?;
    let picked = &results[(mix(seed) as usize) % results.len()];
    let gif_url = picked
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Invalid("nekos.best item missing url".to_string()))?;
    let title = picked
        .get("anime_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Anime Scene")
        .to_string();
    let gif = http.get_uncached_limited(gif_url, &[], MAX_GIF_BYTES)?;
    decode_gif_to_ascii(&gif.body, title, "ANIME", "nekos.best")
}

fn fetch_otaku_anime(http: &Http, seed: u64) -> Result<AsciiScene> {
    let reaction = OTAKU_REACTIONS[(seed as usize) % OTAKU_REACTIONS.len()];
    let url = format!("https://api.otakugifs.xyz/gif?reaction={reaction}");
    let resp =
        http.get_uncached_limited(&url, &[("Accept", "application/json")], MAX_JSON_BYTES)?;
    let json = resp.json()?;
    let gif_url = json
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Invalid("otakugifs returned no url".to_string()))?;
    let mut chars = reaction.chars();
    let label = match chars.next() {
        Some(first) => format!("Anime · {}{}", first.to_uppercase(), chars.as_str()),
        None => "Anime Scene".to_string(),
    };
    let gif = http.get_uncached_limited(gif_url, &[], MAX_GIF_BYTES)?;
    decode_gif_to_ascii(&gif.body, label, "ANIME", "otakugifs.xyz")
}

fn fetch_archive_cinema(http: &Http, seed: u64) -> Result<AsciiScene> {
    let (base_q, fallback_title) = ARCHIVE_QUERIES[(seed as usize) % ARCHIVE_QUERIES.len()];
    let full_q = format!("{base_q} AND format:\"Animated GIF\"");
    let search_url = format!(
        "https://archive.org/advancedsearch.php?q={}&fl[]=identifier,title&sort[]=downloads+desc&rows=12&output=json",
        url_encode_query(&full_q)
    );
    let resp = http.get_uncached_limited(
        &search_url,
        &[("Accept", "application/json")],
        MAX_JSON_BYTES,
    )?;
    let json = resp.json()?;
    let docs = json
        .pointer("/response/docs")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| Error::Invalid("archive.org returned no cinema matches".to_string()))?;

    let start = (mix(seed) as usize) % docs.len();
    for offset in 0..docs.len().min(3) {
        let doc = &docs[(start + offset) % docs.len()];
        let Some(identifier) = doc.get("identifier").and_then(Value::as_str) else {
            continue;
        };
        let raw_title = doc
            .get("title")
            .and_then(|v| {
                v.as_str()
                    .or_else(|| v.as_array().and_then(|a| a.first()).and_then(Value::as_str))
            })
            .unwrap_or(fallback_title);
        let title = clean_cinema_title(raw_title, fallback_title);

        let files_url = format!(
            "https://archive.org/metadata/{}/files",
            url_encode_path_segment(identifier)
        );
        let Ok(files_resp) = http.get_uncached_limited(
            &files_url,
            &[("Accept", "application/json")],
            MAX_JSON_BYTES,
        ) else {
            continue;
        };
        let Ok(files_json) = files_resp.json() else {
            continue;
        };
        let Some(files) = files_json.get("result").and_then(Value::as_array) else {
            continue;
        };

        // Prefer a real Animated GIF between 15 KB and 3.5 MB.
        let best_gif = files
            .iter()
            .filter_map(|f| {
                let name = f.get("name").and_then(Value::as_str)?;
                if !name.to_ascii_lowercase().ends_with(".gif") {
                    return None;
                }
                let size: u64 = f
                    .get("size")
                    .and_then(|s| {
                        s.as_str()
                            .and_then(|t| t.parse().ok())
                            .or_else(|| s.as_u64())
                    })
                    .unwrap_or(100_000);
                if !(12_000..=3_600_000).contains(&size) {
                    return None;
                }
                Some((name, size))
            })
            .min_by_key(|(_, size)| size.abs_diff(450_000));

        let Some((gif_name, _)) = best_gif else {
            continue;
        };
        let download_url = format!(
            "https://archive.org/download/{}/{}",
            url_encode_path_segment(identifier),
            url_encode_path_segment(gif_name)
        );
        if let Ok(gif_resp) = http.get_uncached_limited(&download_url, &[], MAX_GIF_BYTES)
            && let Ok(scene) = decode_gif_to_ascii(&gif_resp.body, title, "CINEMA", "archive.org")
        {
            return Ok(scene);
        }
    }
    Err(Error::Invalid(
        "No decodable animated GIF found in archive.org results".to_string(),
    ))
}

fn clean_cinema_title(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    let clean: String = trimmed.chars().take(48).collect();
    if trimmed.chars().count() > 48 {
        format!("{}…", clean.trim_end())
    } else {
        clean
    }
}

/// Decodes raw animated GIF bytes into a dense `COLS × ROWS` colored [`AsciiScene`].
pub fn decode_gif_to_ascii(
    bytes: &[u8],
    title: String,
    category: &'static str,
    source: &'static str,
) -> Result<AsciiScene> {
    let decoder = GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| Error::Invalid(format!("invalid GIF header: {e}")))?;
    let raw_frames = decoder
        .into_frames()
        .collect_frames()
        .map_err(|e| Error::Invalid(format!("invalid GIF frames: {e}")))?;
    if raw_frames.len() < 2 {
        return Err(Error::Invalid("GIF has fewer than 2 frames".to_string()));
    }

    let step = raw_frames.len().div_ceil(MAX_FRAMES).max(1);
    let mut sampled = Vec::with_capacity(raw_frames.len().min(MAX_FRAMES));
    for (idx, frame) in raw_frames.into_iter().enumerate() {
        if idx % step != 0 {
            continue;
        }
        let (num, den) = frame.delay().numer_denom_ms();
        // Like browsers, treat missing / tiny delays as 100 ms.
        let base_ms = match num.checked_div(den) {
            Some(ms) if ms >= 20 => ms,
            _ => 100,
        };
        let delay_ms = (base_ms * step as u32).clamp(40, 200);
        sampled.push((sample_cells(frame.buffer()), delay_ms));
    }
    if sampled.len() < 2 {
        return Err(Error::Invalid("Not enough sampled GIF frames".to_string()));
    }

    let (lo, hi) = scene_levels(sampled.iter().map(|(cells, _)| cells.as_slice()));
    let frames = sampled
        .iter()
        .map(|(cells, delay_ms)| AsciiFrame {
            lines: cells_to_lines(cells, lo, hi),
            delay_ms: *delay_ms,
        })
        .collect();

    Ok(AsciiScene {
        title,
        category,
        source,
        frames,
    })
}

/// Average color and luminance of one grid cell.
#[derive(Debug, Clone, Copy)]
struct Cell {
    r: f32,
    g: f32,
    b: f32,
    lum: f32,
}

/// Center-crops a frame to the grid's aspect and area-averages it into `COLS × ROWS` cells.
fn sample_cells(img: &RgbaImage) -> Vec<Cell> {
    let w = img.width().max(1) as f32;
    let h = img.height().max(1) as f32;
    let target_aspect = (COLS as f32 * CELL_ASPECT) / (ROWS as f32);
    let (crop_x, crop_y, crop_w, crop_h) = if w / h > target_aspect {
        let new_w = h * target_aspect;
        ((w - new_w) * 0.5, 0.0, new_w, h)
    } else {
        let new_h = w / target_aspect;
        (0.0, (h - new_h) * 0.5, w, new_h)
    };
    let cell_w = crop_w / COLS as f32;
    let cell_h = crop_h / ROWS as f32;
    let max_x = img.width().saturating_sub(1);
    let max_y = img.height().saturating_sub(1);
    let n = (SAMPLES * SAMPLES) as f32;

    let mut cells = Vec::with_capacity(COLS * ROWS);
    for row in 0..ROWS {
        for col in 0..COLS {
            let (mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let fx = (sx as f32 + 0.5) / SAMPLES as f32;
                    let fy = (sy as f32 + 0.5) / SAMPLES as f32;
                    let px = ((crop_x + (col as f32 + fx) * cell_w) as u32).min(max_x);
                    let py = ((crop_y + (row as f32 + fy) * cell_h) as u32).min(max_y);
                    let p = img.get_pixel(px, py).0;
                    // Transparent pixels fade to the black screen.
                    let a = f32::from(p[3]) / 255.0;
                    r += f32::from(p[0]) * a;
                    g += f32::from(p[1]) * a;
                    b += f32::from(p[2]) * a;
                }
            }
            let (r, g, b) = (r / n, g / n, b / n);
            let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            cells.push(Cell { r, g, b, lum });
        }
    }
    cells
}

/// Black / white points shared by every frame of a scene (2nd .. 98.5th luminance percentile),
/// so brightness stays stable across frames instead of pumping.
fn scene_levels<'a>(frames: impl Iterator<Item = &'a [Cell]>) -> (f32, f32) {
    let mut lums: Vec<f32> = frames
        .flat_map(|cells| cells.iter().map(|c| c.lum))
        .collect();
    if lums.is_empty() {
        return (0.0, 255.0);
    }
    lums.sort_unstable_by(|a, b| a.total_cmp(b));
    let at = |q: f32| lums[((lums.len() as f32 * q) as usize).min(lums.len() - 1)];
    (at(0.02), at(0.985))
}

/// Rounds a channel to 5 bits so neighbouring cells share colors (fewer highlight runs).
fn quantize(channel: f32) -> u32 {
    ((channel.clamp(0.0, 255.0) as u32 + 4).min(255)) & 0xF8
}

/// Turns one frame's cells into `ROWS` lines of `COLS` glyphs with run-length colors.
fn cells_to_lines(cells: &[Cell], lo: f32, hi: f32) -> Vec<AsciiLine> {
    let range = (hi - lo).max(40.0);
    let norms: Vec<f32> = cells
        .iter()
        .map(|c| ((c.lum - lo) / range).clamp(0.0, 1.0))
        .collect();
    let norm_at = |row: isize, col: isize| {
        let row = row.clamp(0, ROWS as isize - 1) as usize;
        let col = col.clamp(0, COLS as isize - 1) as usize;
        norms[row * COLS + col]
    };
    let ramp_max = (RAMP.len() - 1) as f32;

    let mut lines = Vec::with_capacity(ROWS);
    for row in 0..ROWS {
        let mut text = String::with_capacity(COLS);
        let mut spans: Vec<(Range<usize>, u32)> = Vec::new();
        for col in 0..COLS {
            let cell = cells[row * COLS + col];
            let norm = norms[row * COLS + col];
            if norm <= BLANK_BELOW {
                text.push(' ');
                continue;
            }
            let shaped = norm.powf(GAMMA);
            let mut ch = RAMP[((shaped * ramp_max).round() as usize).min(RAMP.len() - 1)] as char;

            // Sobel on normalized luminance: strong contours become directional strokes.
            let (r, c) = (row as isize, col as isize);
            let gx = (norm_at(r - 1, c + 1) + 2.0 * norm_at(r, c + 1) + norm_at(r + 1, c + 1))
                - (norm_at(r - 1, c - 1) + 2.0 * norm_at(r, c - 1) + norm_at(r + 1, c - 1));
            let gy = (norm_at(r + 1, c - 1) + 2.0 * norm_at(r + 1, c) + norm_at(r + 1, c + 1))
                - (norm_at(r - 1, c - 1) + 2.0 * norm_at(r - 1, c) + norm_at(r - 1, c + 1));
            if norm > 0.12 && gx.hypot(gy) > EDGE_THRESHOLD {
                // The contour runs perpendicular to the gradient (screen y grows downwards).
                let angle = (gy.atan2(gx).to_degrees() + 90.0).rem_euclid(180.0);
                ch = match angle {
                    a if !(22.5..157.5).contains(&a) => '-',
                    a if a < 67.5 => '\\',
                    a if a < 112.5 => '|',
                    _ => '/',
                };
            }
            text.push(ch);

            // Keep the hue (slightly saturated) but let brightness follow the normalized
            // luminance, so dark scenes stay readable and highlights pop.
            let gray = cell.lum;
            let saturate = |v: f32| gray + (v - gray) * 1.25;
            let target = (0.18 + 0.82 * shaped) * 255.0;
            let gain = target / gray.max(1.0);
            let (mut cr, mut cg, mut cb) = (
                saturate(cell.r) * gain,
                saturate(cell.g) * gain,
                saturate(cell.b) * gain,
            );
            // Never draw a glyph darker than the screen can show.
            let peak = cr.max(cg).max(cb);
            if peak < 70.0 {
                let lift = 70.0 / peak.max(1.0);
                if peak > 0.0 {
                    (cr, cg, cb) = (cr * lift, cg * lift, cb * lift);
                } else {
                    (cr, cg, cb) = (70.0, 70.0, 70.0);
                }
            }
            let rgb = (quantize(cr) << 16) | (quantize(cg) << 8) | quantize(cb);
            match spans.last_mut() {
                Some((last, last_rgb)) if *last_rgb == rgb && last.end == col => last.end = col + 1,
                _ => spans.push((col..col + 1, rgb)),
            }
        }
        lines.push(AsciiLine { text, spans });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame, Rgba};

    #[test]
    fn decodes_synthetic_animated_gif_into_dense_colored_ascii() {
        let mut bytes = Vec::new();
        {
            let mut encoder = GifEncoder::new(&mut bytes);
            for f in 0..4u8 {
                let mut img = RgbaImage::new(64, 32);
                for y in 0..32 {
                    for x in 0..64 {
                        let r = ((x as u16 * 4 + f as u16 * 40) % 256) as u8;
                        let g = ((y as u16 * 8) % 256) as u8;
                        let b = 180u8.wrapping_sub(f * 30);
                        img.put_pixel(x, y, Rgba([r, g, b, 255]));
                    }
                }
                let frame = Frame::from_parts(img, 0, 0, Delay::from_numer_denom_ms(75, 1));
                encoder.encode_frame(frame).unwrap();
            }
        }

        let scene = decode_gif_to_ascii(&bytes, "Test Film".to_string(), "CINEMA", "test").unwrap();
        assert_eq!(scene.frames.len(), 4);
        for frame in &scene.frames {
            assert_eq!(frame.lines.len(), ROWS);
            assert!(frame.lines.iter().all(|l| l.text.len() == COLS));
            let non_space: usize = frame
                .lines
                .iter()
                .map(|l| l.text.bytes().filter(|&b| b != b' ').count())
                .sum();
            assert!(
                non_space > (COLS * ROWS) / 2,
                "expected dense ASCII frame, got only {non_space} glyphs"
            );
            assert!(frame.lines.iter().any(|l| !l.spans.is_empty()));
        }
        let _ = scene.frame_at(0.5);
    }

    #[test]
    fn brightness_is_normalized_per_scene_not_per_frame() {
        let mut bytes = Vec::new();
        {
            let mut encoder = GifEncoder::new(&mut bytes);
            for scale in [1.0f32, 0.3] {
                let mut img = RgbaImage::new(128, 32);
                for y in 0..32 {
                    for x in 0..128 {
                        let v = (x as f32 * 2.0 * scale) as u8;
                        img.put_pixel(x, y, Rgba([v, v, v, 255]));
                    }
                }
                let frame = Frame::from_parts(img, 0, 0, Delay::from_numer_denom_ms(80, 1));
                encoder.encode_frame(frame).unwrap();
            }
        }
        let scene = decode_gif_to_ascii(&bytes, "Fade".to_string(), "CINEMA", "test").unwrap();
        let dense = |frame: &AsciiFrame| {
            frame
                .lines
                .iter()
                .flat_map(|l| l.text.bytes())
                .filter(|b| matches!(b, b'#' | b'@' | b'S' | b'%'))
                .count()
        };
        assert!(
            dense(&scene.frames[0]) > dense(&scene.frames[1]) * 2,
            "the darker frame must stay darker instead of being re-stretched"
        );
    }

    #[test]
    fn contours_get_directional_glyphs() {
        // A bright square on black: its sides must turn into | and - strokes.
        let mut img = RgbaImage::new(224, 104);
        for y in 0..104 {
            for x in 0..224 {
                let inside = (56..168).contains(&x) && (26..78).contains(&y);
                let v = if inside { 255 } else { 0 };
                img.put_pixel(x, y, Rgba([v, v, v, 255]));
            }
        }
        let cells = sample_cells(&img);
        let (lo, hi) = scene_levels(std::iter::once(cells.as_slice()));
        let text: String = cells_to_lines(&cells, lo, hi)
            .iter()
            .map(|l| l.text.as_str())
            .collect();
        assert!(text.contains('|'), "vertical edges");
        assert!(text.contains('-'), "horizontal edges");
        assert!(text.contains('@'), "bright fill");
    }

    #[test]
    fn mixer_produces_distinct_values_for_consecutive_seeds() {
        let a = mix(1);
        let b = mix(2);
        let c = mix(3);
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
    }
}
