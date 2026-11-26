//! The server's per-frame path, headless and A/B: JPEG decode → `Format::request` →
//! `ImageRequest::transplace`, written into a sink instead of a terminal. Side A is upstream
//! easytgp (`easytgp_ref`, pinned commit), side B is this tree's. Both run the same calls
//! `tui::session::place_frame` makes, on the same encoded frames, interleaved in blocks.
//!
//! Also measured, to decide what is worth changing: PNG compression levels, how much of a
//! browser frame actually changes between frames, and the pty rewrite (`cell_map`).

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        ALLOC_BYTES.fetch_add(l.size() as u64, Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        ALLOC_BYTES.fetch_add(n as u64, Relaxed);
        System.realloc(p, l, n)
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

/// The terminal, reduced to a byte counter that can also keep what it was sent.
#[derive(Clone, Default)]
struct Sink {
    count: Arc<AtomicU64>,
    kept: Arc<Mutex<Option<Vec<u8>>>>,
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.count.fetch_add(b.len() as u64, Relaxed);
        if let Some(kept) = self.kept.lock().expect("sink").as_mut() {
            kept.extend_from_slice(b);
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Sink {
    fn keep(&self) {
        *self.kept.lock().expect("sink") = Some(Vec::new());
    }
    fn take(&self) -> Vec<u8> {
        self.kept.lock().expect("sink").take().expect("keep() first")
    }
}

fn cycles() -> u64 {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_rdtsc()
    }
    #[cfg(not(target_arch = "x86_64"))]
    0
}

/// Per-frame measurements of one side.
#[derive(Default)]
struct Stats {
    total: Vec<u64>,
    decode: Vec<u64>,
    stage: Vec<u64>,
    transmit: Vec<u64>,
    cycles: Vec<u64>,
    allocs: u64,
    alloc_bytes: u64,
    out_bytes: u64,
}

fn pct(v: &[u64], q: f64) -> u64 {
    let mut v = v.to_vec();
    v.sort_unstable();
    v[((v.len() - 1) as f64 * q).round() as usize]
}

impl Stats {
    fn json(&self) -> String {
        let n = self.total.len() as u64;
        format!(
            "{{\"frames\":{n},\"p50_ns\":{},\"p95_ns\":{},\"p99_ns\":{},\"p50_cycles\":{},\"decode_p50_ns\":{},\"stage_p50_ns\":{},\"transmit_p50_ns\":{},\"allocs_per_frame\":{},\"alloc_bytes_per_frame\":{},\"out_bytes_per_frame\":{}}}",
            pct(&self.total, 0.5),
            pct(&self.total, 0.95),
            pct(&self.total, 0.99),
            pct(&self.cycles, 0.5),
            pct(&self.decode, 0.5),
            pct(&self.stage, 0.5),
            pct(&self.transmit, 0.5),
            self.allocs / n,
            self.alloc_bytes / n,
            self.out_bytes / n,
        )
    }
}

macro_rules! side {
    ($m:ident, $tg:ident) => {
        mod $m {
            use super::*;
            use $tg as tg;

            pub fn init(sink: Sink) -> Arc<tg::Controller> {
                assert!(tg::set_sink(Box::new(sink)), "one sink per crate");
                tg::Controller::init_with_pipe(std::io::empty()).expect("controller").0
            }

            /// Exactly `place_frame`'s work for one frame with pixels.
            fn frame<F: tg::Format>(c: &tg::Controller, jpeg: &[u8], s: &mut Stats, sink: &Sink, record: bool) {
                let a0 = (ALLOCS.load(Relaxed), ALLOC_BYTES.load(Relaxed));
                let o0 = sink.count.load(Relaxed);
                let c0 = cycles();
                let t0 = Instant::now();
                let d = turbojpeg::decompress(jpeg, turbojpeg::PixelFormat::RGB).expect("decode");
                let pixels = image::RgbImage::from_raw(d.width as u32, d.height as u32, d.pixels).expect("size");
                let t1 = Instant::now();
                let request = F::request(c, pixels).expect("stage");
                let t2 = Instant::now();
                let placement = tg::PlacementRequest {
                    cols: Some(120),
                    rows: Some(40),
                    z: Some(i32::MIN),
                    placement_id: Some(98),
                    fix_cursor: true,
                    at: Some((2, 3)),
                    ..Default::default()
                };
                // The future waits for the terminal's acknowledgement, which a sink never sends;
                // the bytes are on the wire once `transplace` returns.
                drop(request.transplace(7, placement));
                let t3 = Instant::now();
                let cy = cycles() - c0;
                if record {
                    s.total.push((t3 - t0).as_nanos() as u64);
                    s.decode.push((t1 - t0).as_nanos() as u64);
                    s.stage.push((t2 - t1).as_nanos() as u64);
                    s.transmit.push((t3 - t2).as_nanos() as u64);
                    s.cycles.push(cy);
                    s.allocs += ALLOCS.load(Relaxed) - a0.0;
                    s.alloc_bytes += ALLOC_BYTES.load(Relaxed) - a0.1;
                    s.out_bytes += sink.count.load(Relaxed) - o0;
                }
            }

            pub fn run(format: &str, c: &tg::Controller, jpeg: &[u8], s: &mut Stats, sink: &Sink, record: bool) {
                match format {
                    "png" => frame::<tg::Png>(c, jpeg, s, sink, record),
                    "rgb" => frame::<tg::Rgb>(c, jpeg, s, sink, record),
                    "shm" => frame::<tg::Shm>(c, jpeg, s, sink, record),
                    other => panic!("no format {other}"),
                }
            }
        }
    };
}

side!(a, easytgp_ref);
side!(b, easytgp);

/// A window picture, B,G,R,A. `Browser` is a page — flat background, text-like strokes and a
/// playing video rectangle. `Video` is every pixel changing every frame.
#[derive(Clone, Copy, Debug)]
enum Content {
    Browser,
    Video,
}

fn picture(w: u32, h: u32, content: Content, t: u32) -> Vec<u8> {
    let mut px = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let (r, g, b) = match content {
                Content::Browser => {
                    let in_video = x > w / 8 && x < w * 5 / 8 && y > h / 6 && y < h * 4 / 6;
                    if in_video {
                        let v = (x / 3 + y / 2 + t * 4) & 0xff;
                        (v as u8, (v ^ (y & 0x3f)) as u8, ((x + t) & 0xff) as u8)
                    } else if (y % 18) < 12 && ((x / 7 + y / 18 * 3) % 11) < 8 && x > w * 5 / 8 + 10 {
                        (30, 30, 30)
                    } else {
                        (250, 250, 248)
                    }
                }
                Content::Video => {
                    let v = x.wrapping_mul(7) ^ y.wrapping_mul(13) ^ t.wrapping_mul(31);
                    ((v + x) as u8, (v >> 2) as u8, (y + t) as u8)
                }
            };
            px[i] = b;
            px[i + 1] = g;
            px[i + 2] = r;
            px[i + 3] = 0xff;
        }
    }
    px
}

fn jpeg_frames(w: u32, h: u32, content: Content, n: u32) -> Vec<Vec<u8>> {
    let mut encoder = turbojpeg::Compressor::new().expect("jpeg encoder");
    encoder.set_quality(80).expect("quality");
    (0..n)
        .map(|t| {
            let px = picture(w, h, content, t);
            let image = turbojpeg::Image {
                pixels: px.as_slice(),
                width: w as usize,
                pitch: w as usize * 4,
                height: h as usize,
                format: turbojpeg::PixelFormat::BGRX,
            };
            encoder.compress_to_vec(image).expect("encode")
        })
        .collect()
}

/// What a codec-level decision would save, measured rather than assumed.
fn studies(frames: &[Vec<u8>], w: u32, h: u32, content: Content, json: &mut Vec<String>) {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    use image::ImageEncoder;
    let decoded: Vec<Vec<u8>> =
        frames.iter().map(|f| turbojpeg::decompress(f, turbojpeg::PixelFormat::RGB).expect("decode").pixels).collect();
    for (name, level) in [("default", CompressionType::Default), ("fast", CompressionType::Fast)] {
        let mut times = Vec::new();
        let mut size = 0;
        for px in &decoded {
            let mut out = Vec::with_capacity(px.len());
            let t0 = Instant::now();
            PngEncoder::new_with_quality(&mut out, level, FilterType::Adaptive)
                .write_image(px, w, h, image::ExtendedColorType::Rgb8)
                .expect("png");
            times.push(t0.elapsed().as_nanos() as u64);
            size += out.len();
        }
        let size = size / decoded.len();
        eprintln!("  png {name:>7}: {:>6} µs, {:>6} KiB", pct(&times, 0.5) / 1000, size / 1024);
        json.push(format!("{{\"study\":\"png_{name}\",\"width\":{w},\"height\":{h},\"content\":\"{content:?}\",\"p50_ns\":{},\"bytes\":{size}}}", pct(&times, 0.5)));
    }
    // Between consecutive decoded frames: the bounding box of the rows and columns that differ.
    let row = w as usize * 3;
    let mut fractions = Vec::new();
    let mut times = Vec::new();
    for pair in decoded.windows(2) {
        let t0 = Instant::now();
        let rows: Vec<usize> = (0..h as usize).filter(|&y| pair[0][y * row..(y + 1) * row] != pair[1][y * row..(y + 1) * row]).collect();
        let (mut x0, mut x1) = (row, 0);
        for &y in &rows {
            let (a, b) = (&pair[0][y * row..(y + 1) * row], &pair[1][y * row..(y + 1) * row]);
            x0 = x0.min(a.iter().zip(b).position(|(p, q)| p != q).expect("row differs"));
            x1 = x1.max(row - a.iter().rev().zip(b.iter().rev()).position(|(p, q)| p != q).expect("row differs"));
        }
        times.push(t0.elapsed().as_nanos() as u64);
        let area = match rows.as_slice() {
            [] => 0.0,
            [first, .., last] | [first @ last] => ((last - first + 1) * (x1 - x0)) as f64 / (h as usize * row) as f64,
        };
        fractions.push((area * 1000.0) as u64);
    }
    eprintln!("  changed bounding box: {:.1}% of the frame (p50), found in {} µs", pct(&fractions, 0.5) as f64 / 10.0, pct(&times, 0.5) / 1000);
    json.push(format!(
        "{{\"study\":\"dirty_rect\",\"width\":{w},\"height\":{h},\"content\":\"{content:?}\",\"changed_fraction_p50\":{},\"scan_p50_ns\":{}}}",
        pct(&fractions, 0.5) as f64 / 1000.0,
        pct(&times, 0.5)
    ));
}

/// A pty stream shaped like a colourful full-screen program: SGR runs, cursor moves, wide glyphs.
fn pty_stream(bytes: usize) -> Vec<u8> {
    let mut s = Vec::with_capacity(bytes + 256);
    let mut i = 0u32;
    while s.len() < bytes {
        write!(s, "\x1b[{};1H", i % 50 + 1).expect("vec");
        for c in 0..20u32 {
            write!(s, "\x1b[38;2;{};{};{}m\x1b[48;5;{}m", (i * 7 + c) % 256, (c * 13) % 256, 200, (i + c) % 256).expect("vec");
            s.extend_from_slice("word ".as_bytes());
            if c % 7 == 0 {
                s.extend_from_slice("漢字→é ".as_bytes());
            }
        }
        s.extend_from_slice(b"\x1b[0m\r\n");
        i += 1;
    }
    s
}

fn cell_map_bench(json: &mut Vec<String>) {
    let stream = pty_stream(4 << 20);
    let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
    for (label, rewrite) in [("identity", false), ("rewrite_10pct", true)] {
        let mut best = u64::MAX;
        let mut out_len = 0;
        let a0 = ALLOCS.load(Relaxed);
        for _ in 0..3 {
            let mut terminal = vt100::Parser::new(
                std::num::NonZeroU16::new(50).expect("rows"),
                std::num::NonZeroU16::new(200).expect("cols"),
                0,
            );
            let mut out = Vec::with_capacity(stream.len() * 2);
            let mut map = cell_map::CellMap::new();
            let mut n = 0u32;
            let mut f = |mut cell: cell_map::Cell| {
                n = n.wrapping_add(1);
                if rewrite && n % 10 == 0 {
                    cell.symbol = '#';
                }
                cell
            };
            let t0 = Instant::now();
            rt.block_on(map.map(&mut terminal, &stream[..], &mut out, &mut f)).expect("map");
            best = best.min(t0.elapsed().as_nanos() as u64);
            out_len = out.len();
        }
        let allocs = (ALLOCS.load(Relaxed) - a0) / 3;
        let mbps = stream.len() as f64 / (best as f64 / 1e9) / 1e6;
        eprintln!("cell_map {label:>14}: {mbps:.1} MB/s ({allocs} allocs per 4 MiB)");
        json.push(format!("{{\"study\":\"cell_map_{label}\",\"input_bytes\":{},\"best_ns\":{best},\"mb_per_s\":{mbps:.1},\"allocs\":{allocs},\"out_bytes\":{out_len}}}", stream.len()));
    }
}

fn main() {
    let rounds: usize = std::env::var("ROUNDS").ok().map(|v| v.parse().expect("ROUNDS is a number")).unwrap_or(8);
    match std::env::args().nth(1).as_deref() {
        Some("serve") => serve(rounds),
        _ => {
            let (json, all_equal) = run_all(rounds);
            println!("{json}");
            assert!(all_equal, "the patched transmit path changed bytes on the wire");
        }
    }
}

/// The dashboard: the benchmark runs once at start on this machine, and the page reads its JSON.
fn serve(rounds: usize) {
    use std::io::{BufRead, BufReader};
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let result: Arc<Mutex<Option<String>>> = Arc::default();
    let slot = result.clone();
    std::thread::spawn(move || {
        let (json, _) = run_all(rounds);
        *slot.lock().expect("result") = Some(json);
    });
    let listener = std::net::TcpListener::bind(format!("0.0.0.0:{port}")).expect("bind");
    eprintln!("dashboard on :{port}");
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut line = String::new();
        if BufReader::new(&stream).read_line(&mut line).is_err() {
            continue;
        }
        let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
        let (status, kind, body) = match path.as_str() {
            "/results.json" => match result.lock().expect("result").clone() {
                Some(json) => ("200 OK", "application/json", json),
                None => ("503 Service Unavailable", "application/json", "{\"running\":true}".to_string()),
            },
            "/health" => ("200 OK", "text/plain", "ok".to_string()),
            _ => ("200 OK", "text/html; charset=utf-8", include_str!("dashboard.html").to_string()),
        };
        let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}", body.len());
    }
}

fn run_all(rounds: usize) -> (String, bool) {
    let (sa, sb) = (Sink::default(), Sink::default());
    let (ca, cb) = (a::init(sa.clone()), b::init(sb.clone()));
    let mut json = Vec::new();
    let mut all_equal = true;
    for (w, h) in [(1280u32, 720u32), (1920, 1080)] {
        for content in [Content::Browser, Content::Video] {
            let frames = jpeg_frames(w, h, content, 12);
            eprintln!("{w}x{h} {content:?}");
            studies(&frames, w, h, content, &mut json);
            for format in ["png", "rgb", "shm"] {
                // Equivalence first: every frame's escape, byte for byte. Sequential, so the two
                // sides' shared memory names (pid + per-crate serial) line up and never collide.
                let mut equal = true;
                for f in &frames {
                    sa.keep();
                    a::run(format, &ca, f, &mut Stats::default(), &sa, false);
                    let bytes_a = sa.take();
                    sb.keep();
                    b::run(format, &cb, f, &mut Stats::default(), &sb, false);
                    equal &= bytes_a == sb.take();
                }
                all_equal &= equal;
                let (mut xa, mut xb) = (Stats::default(), Stats::default());
                for _ in 0..rounds {
                    for f in &frames {
                        a::run(format, &ca, f, &mut xa, &sa, true);
                    }
                    for f in &frames {
                        b::run(format, &cb, f, &mut xb, &sb, true);
                    }
                }
                let (pa, pb) = (pct(&xa.total, 0.5), pct(&xb.total, 0.5));
                eprintln!(
                    "  {format}: p50 A {:>6} µs  B {:>6} µs  ({:+.1}%)  transmit A {:>5} B {:>5} µs  alloc/frame A {:>6} KiB B {:>6} KiB  identical={equal}",
                    pa / 1000,
                    pb / 1000,
                    (pb as f64 / pa as f64 - 1.0) * 100.0,
                    pct(&xa.transmit, 0.5) / 1000,
                    pct(&xb.transmit, 0.5) / 1000,
                    xa.alloc_bytes / xa.total.len() as u64 / 1024,
                    xb.alloc_bytes / xb.total.len() as u64 / 1024,
                );
                json.push(format!(
                    "{{\"path\":\"{format}\",\"width\":{w},\"height\":{h},\"content\":\"{content:?}\",\"escape_bytes_identical\":{equal},\"a_upstream\":{},\"b_patched\":{}}}",
                    xa.json(),
                    xb.json()
                ));
            }
        }
    }
    cell_map_bench(&mut json);
    let host = std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("model name")).map(|l| l.split(':').nth(1).map(str::trim).map(String::from)))
        .flatten();
    let json = format!(
        "{{\"cpu\":{:?},\"threads\":{},\"rounds\":{rounds},\"all_escapes_identical\":{all_equal},\"results\":[{}]}}",
        host.as_deref().unwrap_or("unmeasured"),
        std::thread::available_parallelism().map(|n| n.get()).map_or("null".into(), |n| n.to_string()),
        json.join(",")
    );
    (json, all_equal)
}
