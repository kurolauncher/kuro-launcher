//! Overwatch's multi-kill banner ("TRIPLE KILL", "TROIS VICTIMES À LA SUITE"…),
//! shown under the crosshair for the player's own kills. Its font can't be read
//! by OCR and its text changes with the language, but the skull before it always
//! carries one star per kill: 2 for a double, 3 for a triple, up to 5.

use crate::screen_probe::{Bgra, Roi};

/// The four skulls (2, 3, 4, 5 stars), whiteness, as drawn at 1080p.
static SKULLS: &[u8; TW * TH * 4] = include_bytes!("ow_multikill.gray");
const TW: usize = 44;
const TH: usize = 54;

/// Where the skull shows at 1080p: left of the centre, further left when the
/// text is longer. The height never changes.
const AREA: (f32, f32, usize, usize) = (640.0, 742.0, 330, 62);

/// On 57 recordings the banner scores 0.75 to 1, anything else 0.70 at most.
const SURE: f32 = 0.78;

/// The part of the screen to read. The interface is centred at the bottom.
pub fn roi(width: u32, height: u32) -> Roi {
    let (w, h) = (width as f32, height as f32);
    let s = (w / 1920.0).min(h / 1080.0);
    Roi {
        x: 0.5 + (AREA.0 - 960.0) * s / w,
        y: 1.0 - (1080.0 - AREA.1) * s / h,
        w: AREA.2 as f32 * s / w,
        h: AREA.3 as f32 * s / h,
    }
}

/// How white each pixel is (the banner is white on a red glow), at 1080p size.
fn whiteness(img: &Bgra) -> Vec<f32> {
    let (w, h) = (img.w as usize, img.h as usize);
    let at = |x: usize, y: usize| {
        let i = (y.min(h - 1) * w + x.min(w - 1)) * 4;
        f32::from(img.px[i].min(img.px[i + 1]).min(img.px[i + 2]))
    };
    let (sx, sy) = (w as f32 / AREA.2 as f32, h as f32 / AREA.3 as f32);
    let mut out = Vec::with_capacity(AREA.2 * AREA.3);
    for y in 0..AREA.3 {
        for x in 0..AREA.2 {
            // Four smoothed samples per pixel: right for smaller and bigger screens.
            let mut sum = 0.0;
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let fx = ((x as f32 + dx) * sx - 0.5).max(0.0);
                let fy = ((y as f32 + dy) * sy - 0.5).max(0.0);
                let (ix, iy) = (fx as usize, fy as usize);
                let (tx, ty) = (fx - ix as f32, fy - iy as f32);
                sum += (at(ix, iy) * (1.0 - tx) + at(ix + 1, iy) * tx) * (1.0 - ty)
                    + (at(ix, iy + 1) * (1.0 - tx) + at(ix + 1, iy + 1) * tx) * ty;
            }
            out.push(sum / 4.0);
        }
    }
    out
}

/// Templates with their mean removed and a length of 1.
fn skulls() -> &'static [Vec<f32>] {
    static READY: std::sync::OnceLock<Vec<Vec<f32>>> = std::sync::OnceLock::new();
    READY.get_or_init(|| {
        SKULLS
            .chunks_exact(TW * TH)
            .map(|t| {
                let mean = t.iter().map(|p| f32::from(*p)).sum::<f32>() / t.len() as f32;
                let len = t.iter().map(|p| (f32::from(*p) - mean).powi(2)).sum::<f32>().sqrt();
                t.iter().map(|p| (f32::from(*p) - mean) / len).collect()
            })
            .collect()
    })
}

/// How much the picture at (x, y) looks like `skull`, looking at one pixel out
/// of `step` in both directions.
fn likeness(img: &[f32], x: usize, y: usize, skull: &[f32], step: usize) -> f32 {
    let (mut n, mut s, mut q, mut dot, mut ts, mut tq) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for ty in (0..TH).step_by(step) {
        let row = &img[(y + ty) * AREA.2 + x..][..TW];
        let trow = &skull[ty * TW..][..TW];
        for tx in (0..TW).step_by(step) {
            let (p, t) = (row[tx], trow[tx]);
            n += 1.0;
            s += p;
            q += p * p;
            dot += p * t;
            ts += t;
            tq += t * t;
        }
    }
    let spread = q - s * s / n;
    // A flat picture looks like nothing.
    if spread < n * 25.0 {
        return 0.0;
    }
    (dot - s * ts / n) / (spread * (tq - ts * ts / n)).sqrt()
}

/// The kills announced by the banner on screen (2 to 5), None without a banner.
pub fn multi_kill(img: &Bgra) -> Option<u32> {
    best_match(img).filter(|(_, score)| *score >= SURE).map(|(kills, _)| kills)
}

fn best_match(img: &Bgra) -> Option<(u32, f32)> {
    if img.w < 40 || img.h < 10 {
        return None;
    }
    let white = whiteness(img);
    let mut best: Option<(u32, f32)> = None;
    for (i, skull) in skulls().iter().enumerate() {
        // A rough look everywhere, then a full one around the best places.
        let mut rough: Vec<(f32, usize, usize)> = Vec::new();
        for y in (0..=AREA.3 - TH).step_by(2) {
            for x in (0..=AREA.2 - TW).step_by(2) {
                let l = likeness(&white, x, y, skull, 3);
                if l > 0.4 {
                    rough.push((l, x, y));
                }
            }
        }
        rough.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, x, y) in rough.into_iter().take(3) {
            for fy in y.saturating_sub(1)..=(y + 1).min(AREA.3 - TH) {
                for fx in x.saturating_sub(1)..=(x + 1).min(AREA.2 - TW) {
                    let l = likeness(&white, fx, fy, skull, 1);
                    if best.is_none_or(|(_, b)| l > b) {
                        best = Some((i as u32 + 2, l));
                    }
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The banner's area with `skull` drawn at (x, y) over a game-like background.
    fn screen(skull: Option<usize>, x: usize, y: usize) -> Bgra {
        let mut px = Vec::new();
        for i in 0..AREA.2 * AREA.3 {
            let (cx, cy) = (i % AREA.2, i / AREA.2);
            let bg = 30 + ((cx * 7 + cy * 13) % 60) as u8;
            let mut v = bg;
            if let Some(k) = skull {
                if (x..x + TW).contains(&cx) && (y..y + TH).contains(&cy) {
                    v = SKULLS[k * TW * TH + (cy - y) * TW + cx - x].max(bg);
                }
            }
            px.extend([v, v, 255, 255]);
        }
        Bgra { w: AREA.2 as u32, h: AREA.3 as u32, px }
    }

    #[test]
    fn the_stars_give_the_number_of_kills() {
        for k in 0..4 {
            for x in [100, 153, 235] {
                assert_eq!(multi_kill(&screen(Some(k), x, 4)), Some(k as u32 + 2), "{} stars at {x}", k + 2);
            }
        }
        assert_eq!(multi_kill(&screen(None, 0, 0)), None);
        assert_eq!(multi_kill(&Bgra { w: 330, h: 62, px: vec![255; 330 * 62 * 4] }), None);
    }

    #[test]
    fn the_area_follows_the_screen() {
        let r = roi(1920, 1080);
        assert!((r.x * 1920.0 - 640.0).abs() < 0.1 && (r.y * 1080.0 - 742.0).abs() < 0.1);
        // Ultrawide: same height, still centred.
        let r = roi(3440, 1440);
        assert!((r.x * 3440.0 - (1720.0 - 320.0 * 4.0 / 3.0)).abs() < 0.5 && (r.y * 1440.0 - 742.0 * 4.0 / 3.0).abs() < 0.5);
    }

    /// The banners found in recordings, twice per second:
    /// `KURO_OW_CLIPS=<a.mp4;b.mp4> cargo test -- --ignored overwatch_banners --nocapture`
    #[test]
    #[ignore]
    fn overwatch_banners() {
        let Ok(clips) = std::env::var("KURO_OW_CLIPS") else { return };
        let (w, h) = (AREA.2, AREA.3);
        for clip in clips.split(';').filter(|c| !c.is_empty()) {
            let out = std::process::Command::new("ffmpeg")
                .args(["-v", "error", "-threads", "3", "-i", clip, "-vf"])
                .arg(format!("fps=2,scale=1920:1080,crop={w}:{h}:{}:{}", AREA.0, AREA.1))
                .args(["-f", "rawvideo", "-pix_fmt", "bgra", "-"])
                .output()
                .unwrap();
            let (mut seen, mut unsure, mut last, mut spent, mut n) = (Vec::new(), 0.0f32, None, 0u128, 0u128);
            for (i, px) in out.stdout.chunks_exact(w * h * 4).enumerate() {
                let img = Bgra { w: w as u32, h: h as u32, px: px.to_vec() };
                let t = std::time::Instant::now();
                let found = best_match(&img);
                spent += t.elapsed().as_micros();
                n += 1;
                let kills = found.filter(|(_, s)| *s >= SURE).map(|(k, _)| k);
                if kills.is_none() {
                    unsure = unsure.max(found.map_or(0.0, |(_, s)| s));
                }
                if kills != last {
                    if let Some(k) = kills {
                        seen.push(format!("{k}@{}s", i as f32 / 2.0));
                    }
                    last = kills;
                }
            }
            let name = std::path::Path::new(clip).file_name().unwrap_or_default().to_string_lossy().to_string();
            println!("{name} | {} | highest below: {unsure:.2} | {} us", seen.join(" "), spent / n.max(1));
        }
    }
}
