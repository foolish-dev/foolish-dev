//! Generates the `assets/banner-light.svg` profile banner.
//!
//! The crimson "sigil" card shared by every foolish-dev repo banner: a fool's
//! cap (tarot 0) inside a thorned halo, inverted triangle and hairline, then a
//! spaced wordmark and two tagline rows. The card paints its own near-black
//! background so it reads on both light and dark GitHub.
//!
//! Run `cargo run --manifest-path tools/banner-gen/Cargo.toml` to regenerate.
//! Every text constant is emitted verbatim (no XML escaping): keep them free of
//! XML metacharacters (`&`, `<`, `>`, `"`) and of `--`. Static data only.

use std::fmt::Write as _;
use std::path::PathBuf;

const W: f64 = 1200.0;
const H: f64 = 360.0;

const BG: &str = "#0b0a0c";
const BONE: &str = "#ece6da";
const CRIM: &str = "#b01624";
const CRIM2: &str = "#d61f35";
const MUTED: &str = "#8d8a93";
const DIM: &str = "#5d5a63";
const FACE: &str = "#141217";
const FONT: &str = "JetBrains Mono, JetBrainsMono Nerd Font, DejaVu Sans Mono, monospace";

const WORD: &str = "FOOLISH";
const ACCENT: &str = "-DEV";
const LINE1: &str = "agents · models · dotfiles · offensive security";
const LINE2: &str = "RUST  /  ARCH  /  NIRI  /  LOCAL LLMS";

/// The fool's cap, drawn in the 512x512 mark space the frame is built around.
fn mark() -> String {
    format!(
        r##"<g stroke-linejoin="round" stroke-linecap="round">
  <path d="M168 330 C150 260 132 210 108 168 C168 196 206 246 226 318 Z" fill="{FACE}" stroke="{BONE}" stroke-width="7"/>
  <path d="M344 330 C362 260 380 210 404 168 C344 196 306 246 286 318 Z" fill="{FACE}" stroke="{BONE}" stroke-width="7"/>
  <path d="M206 322 C216 240 236 176 256 126 C276 176 296 240 306 322 Z" fill="{FACE}" stroke="{BONE}" stroke-width="7"/>
  <path d="M156 318 Q256 352 356 318 L356 356 Q256 390 156 356 Z" fill="{BONE}"/>
  <circle cx="106" cy="164" r="15" fill="{BONE}"/><circle cx="406" cy="164" r="15" fill="{BONE}"/>
  <circle cx="256" cy="120" r="17" fill="{CRIM2}" filter="url(#eyeglow)"/><circle cx="256" cy="120" r="15" fill="{CRIM2}"/>
  <text x="256" y="430" text-anchor="middle" font-family="JetBrains Mono, monospace" font-weight="800" font-size="40" fill="{CRIM2}">0</text>
</g>"##
    )
}

/// Halo (thorned), outer hairline ring, inverted triangle and vertical hairline.
fn frame(cx: f64, cy: f64, r: f64) -> String {
    let pts: Vec<String> = [210.0_f64, 330.0, 90.0]
        .iter()
        .map(|a| {
            let (sin, cos) = a.to_radians().sin_cos();
            format!("{:.1},{:.1}", cx + r * 0.93 * cos, cy + r * 0.93 * sin)
        })
        .collect();
    let pts = pts.join(" ");
    format!(
        r##"<g fill="none">
  <circle cx="{cx}" cy="{cy}" r="{:.1}" stroke="{CRIM}" stroke-opacity="0.22" stroke-width="{:.2}"/>
  <circle cx="{cx}" cy="{cy}" r="{r:.1}" stroke="{CRIM2}" stroke-opacity="0.75" stroke-width="{:.2}" stroke-dasharray="{:.2} {:.2}"/>
  <polygon points="{pts}" stroke="{CRIM2}" stroke-opacity="0.45" stroke-width="{:.2}"/>
  <line x1="{cx}" y1="{:.1}" x2="{cx}" y2="{:.1}" stroke="{CRIM2}" stroke-opacity="0.35" stroke-width="{:.2}"/>
</g>"##,
        r * 1.08,
        r * 0.008,
        r * 0.03,
        r * 0.012,
        r * 0.06,
        r * 0.01,
        cy - r * 1.2,
        cy + r * 1.2,
        r * 0.008,
    )
}

fn render() -> String {
    let mut s = String::with_capacity(8192);
    let w = &mut s;
    let n = (WORD.chars().count() + ACCENT.chars().count()) as f64;
    let fs = f64::min(104.0, (W - 460.0) / (0.82 * n));
    let ls = fs * 0.21;
    let scale = 0.62;
    let (mx, my) = (190.0, H / 2.0);

    writeln!(
        w,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="foolish-dev: agents, models, dotfiles and offensive security">"##
    )
    .unwrap();
    writeln!(
        w,
        r##"<defs>
  <radialGradient id="glow" cx="0.5" cy="0.5" r="0.5">
    <stop offset="0" stop-color="{CRIM}" stop-opacity="0.38"/>
    <stop offset="1" stop-color="{CRIM}" stop-opacity="0"/>
  </radialGradient>
  <filter id="grain" x="0" y="0" width="100%" height="100%">
    <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" stitchTiles="stitch"/>
    <feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.07 0"/>
  </filter>
  <filter id="eyeglow" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="6"/></filter>
  <clipPath id="card"><rect x="2" y="2" width="{}" height="{}" rx="20"/></clipPath>
</defs>"##,
        W - 4.0,
        H - 4.0
    )
    .unwrap();
    writeln!(w, r##"<g clip-path="url(#card)">"##).unwrap();
    writeln!(
        w,
        r##"<rect x="2" y="2" width="{}" height="{}" rx="20" fill="{BG}"/>"##,
        W - 4.0,
        H - 4.0
    )
    .unwrap();
    writeln!(
        w,
        r##"<ellipse cx="{mx}" cy="{my}" rx="260" ry="220" fill="url(#glow)"/>"##
    )
    .unwrap();
    writeln!(
        w,
        r##"<polygon points="{},{:.1} {:.1},{:.1} {},{:.1}" fill="none" stroke="{CRIM2}" stroke-opacity="0.07" stroke-width="1.5"/>"##,
        W - 40.0,
        H * 0.12,
        W * 0.62,
        H * 0.92,
        W - 40.0,
        H * 0.92
    )
    .unwrap();
    writeln!(
        w,
        r##"<g transform="translate({:.2},{:.2}) scale({scale})">{}{}</g>"##,
        mx - 256.0 * scale,
        my - 256.0 * scale,
        frame(256.0, 256.0, 196.0),
        mark()
    )
    .unwrap();
    writeln!(
        w,
        r##"<line x1="372" y1="70" x2="372" y2="{}" stroke="{CRIM2}" stroke-opacity="0.6" stroke-width="1.5"/>
<circle cx="372" cy="70" r="3" fill="{CRIM2}"/><circle cx="372" cy="{}" r="3" fill="{CRIM2}"/>"##,
        H - 70.0,
        H - 70.0
    )
    .unwrap();
    writeln!(
        w,
        r##"<text xml:space="preserve" x="408" y="186" font-family="{FONT}" font-weight="800" font-size="{fs:.1}" letter-spacing="{ls:.1}" fill="{BONE}">{WORD}<tspan fill="{CRIM2}">{ACCENT}</tspan></text>
<text x="412" y="238" font-family="{FONT}" font-size="22" letter-spacing="3" fill="{MUTED}">{LINE1}</text>
<text x="412" y="276" font-family="{FONT}" font-size="16" letter-spacing="4" fill="{DIM}">{LINE2}</text>"##
    )
    .unwrap();
    writeln!(
        w,
        r##"<rect x="2" y="2" width="{}" height="{}" rx="20" filter="url(#grain)"/>
</g>
<rect x="2.75" y="2.75" width="{}" height="{}" rx="19.25" fill="none" stroke="{CRIM}" stroke-opacity="0.35" stroke-width="1.5"/>
</svg>"##,
        W - 4.0,
        H - 4.0,
        W - 5.5,
        H - 5.5
    )
    .unwrap();
    s
}

fn main() -> std::io::Result<()> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets")
        .join("banner-light.svg");
    std::fs::write(&path, render())?;
    println!("wrote {}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // The committed SVG is a generated artifact; guard against it drifting from
    // the generator. If this fails, run `cargo run` in tools/banner-gen.
    #[test]
    fn committed_asset_matches_render() {
        assert_eq!(
            render(),
            include_str!("../../../assets/banner-light.svg"),
            "assets/banner-light.svg is stale — run `cargo run` in tools/banner-gen"
        );
    }

    #[test]
    fn text_has_no_xml_metacharacters() {
        for text in [WORD, ACCENT, LINE1, LINE2] {
            assert!(
                !text.contains(['&', '<', '>', '"']) && !text.contains("--"),
                "banner text must stay XML-safe: {text:?}"
            );
        }
    }

    #[test]
    fn render_contains_svg_root() {
        let svg = render();
        assert!(
            svg.starts_with("<svg"),
            "rendered SVG should start with opening tag"
        );
        assert!(
            svg.ends_with("</svg>\n"),
            "rendered SVG should end with closing tag"
        );
    }

    #[test]
    fn wordmark_fits_the_card() {
        // width ~= chars * (0.6em advance + 0.21em spacing); must clear the right edge.
        let n = (WORD.chars().count() + ACCENT.chars().count()) as f64;
        let fs = f64::min(104.0, (W - 460.0) / (0.82 * n));
        assert!(408.0 + n * fs * 0.82 <= W - 40.0);
    }

    #[test]
    fn render_has_glow_grain_and_card_clip() {
        let svg = render();
        assert!(svg.contains("<radialGradient id=\"glow\""));
        assert!(svg.contains("<filter id=\"grain\""));
        assert!(svg.contains("clip-path=\"url(#card)\""));
    }
}
