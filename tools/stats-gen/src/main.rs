use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Duration;

// A self-hosted Tokyo Night "gh stats" card: public repos, total stars,
// followers and top languages pulled from the GitHub REST API, rendered to an
// SVG in the same terminal style as the banner. No third-party image service.
//
// fetch() is the only network step; render() is pure and deterministic over a
// Stats, so the rendering is unit-tested while the live data stays out of tests.
// A workflow runs this on a schedule to refresh assets/stats.svg.

const USER: &str = "foolish-dev";

struct Stats {
    repos: u64,
    stars: u64,
    followers: u64,
    langs: Vec<String>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn fetch() -> Stats {
    let token = std::env::var("GITHUB_TOKEN").ok().filter(|t| !t.is_empty());
    let get = |url: &str| -> serde_json::Value {
        let mut req = ureq::get(url)
            .set("User-Agent", "stats-gen")
            .set("Accept", "application/vnd.github+json")
            .timeout(Duration::from_secs(20));
        if let Some(t) = &token {
            req = req.set("Authorization", &format!("Bearer {t}"));
        }
        let body = req
            .call()
            .unwrap_or_else(|e| panic!("GitHub API GET {url}: {e}"))
            .into_string()
            .expect("read GitHub response body");
        serde_json::from_str(&body).expect("parse GitHub JSON")
    };

    let user = get(&format!("https://api.github.com/users/{USER}"));
    let followers = user["followers"].as_u64().unwrap_or(0);
    let public_repos = user["public_repos"].as_u64().unwrap_or(0);

    let repos = get(&format!(
        "https://api.github.com/users/{USER}/repos?per_page=100&type=owner"
    ));
    let mut stars = 0u64;
    let mut lang_counts: HashMap<String, u32> = HashMap::new();
    if let Some(arr) = repos.as_array() {
        for r in arr {
            if r["fork"].as_bool().unwrap_or(false) {
                continue;
            }
            stars += r["stargazers_count"].as_u64().unwrap_or(0);
            if let Some(lang) = r["language"].as_str() {
                *lang_counts.entry(lang.to_string()).or_default() += 1;
            }
        }
    }
    // Most-used first; ties broken by name so the output is stable.
    let mut ranked: Vec<(String, u32)> = lang_counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let langs = ranked.into_iter().take(6).map(|(l, _)| l).collect();

    Stats {
        repos: public_repos,
        stars,
        followers,
        langs,
    }
}

// Tokyo Night accent dots, top-right — the maker's mark, same as the banner.
const PALETTE: [&str; 6] = [
    "#f7768e", "#e0af68", "#9ece6a", "#7dcfff", "#7aa2f7", "#bb9af7",
];

fn render(s: &Stats) -> String {
    let mut out = String::with_capacity(2048);
    let w = &mut out;

    writeln!(
        w,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 190" role="img" aria-label="foolish-dev github stats">"##
    )
    .unwrap();
    writeln!(
        w,
        r##"  <defs><clipPath id="card"><rect x="0" y="0" width="540" height="190" rx="12"/></clipPath></defs>"##
    )
    .unwrap();
    writeln!(
        w,
        r##"  <g clip-path="url(#card)" font-family="ui-monospace, 'JetBrains Mono', 'Fira Code', monospace">"##
    )
    .unwrap();
    writeln!(
        w,
        r##"    <rect x="0" y="0" width="540" height="190" fill="#1a1b26"/>"##
    )
    .unwrap();

    // prompt
    writeln!(
        w,
        r##"    <text x="28" y="40" font-size="15" xml:space="preserve"><tspan fill="#9ece6a" font-weight="600">foolish@github</tspan><tspan fill="#7aa2f7">:~</tspan><tspan fill="#bb9af7">$</tspan><tspan fill="#c0caf5"> gh stats</tspan></text>"##
    )
    .unwrap();
    writeln!(
        w,
        r##"    <line x1="28" y1="56" x2="512" y2="56" stroke="#414868" stroke-width="1"/>"##
    )
    .unwrap();

    // stat rows: key in cyan, value in muted fg
    let rows = [
        ("repos", format!("{} public", s.repos)),
        ("stars", s.stars.to_string()),
        ("followers", s.followers.to_string()),
    ];
    for (i, (key, val)) in rows.iter().enumerate() {
        let y = 90 + i as u32 * 30;
        writeln!(
            w,
            r##"    <text x="28" y="{y}" font-size="14" font-weight="600" fill="#7dcfff">{key}</text>"##
        )
        .unwrap();
        writeln!(
            w,
            r##"    <text x="180" y="{y}" font-size="14" fill="#a9b1d6">{}</text>"##,
            esc(val)
        )
        .unwrap();
    }

    // languages row
    let langs = if s.langs.is_empty() {
        "\u{2014}".to_string()
    } else {
        s.langs
            .iter()
            .map(|l| esc(l))
            .collect::<Vec<_>>()
            .join(" \u{00b7} ")
    };
    writeln!(
        w,
        r##"    <text x="28" y="176" font-size="14" font-weight="600" fill="#7dcfff">langs</text>"##
    )
    .unwrap();
    writeln!(
        w,
        r##"    <text x="180" y="176" font-size="13" fill="#a9b1d6">{langs}</text>"##
    )
    .unwrap();

    for (i, color) in PALETTE.iter().enumerate() {
        let cx = 430 + i as u32 * 16;
        writeln!(
            w,
            r##"    <circle cx="{cx}" cy="34" r="4" fill="{color}"/>"##
        )
        .unwrap();
    }

    writeln!(w, "  </g>").unwrap();
    writeln!(w, "</svg>").unwrap();
    out
}

fn main() -> std::io::Result<()> {
    let svg = render(&fetch());
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets")
        .join("stats.svg");
    std::fs::write(&path, &svg)?;
    println!("wrote {} ({} bytes)", path.display(), svg.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_is_deterministic_and_well_formed() {
        let s = Stats {
            repos: 12,
            stars: 340,
            followers: 56,
            langs: vec!["Rust".into(), "Python".into()],
        };
        let a = render(&s);
        assert_eq!(
            a,
            render(&s),
            "render must be deterministic for fixed stats"
        );
        assert!(a.starts_with("<svg") && a.trim_end().ends_with("</svg>"));
        assert!(a.contains("12 public"));
        assert!(a.contains(">340<"));
        assert!(a.contains("Rust \u{00b7} Python"));
    }

    #[test]
    fn langs_are_xml_escaped() {
        let s = Stats {
            repos: 0,
            stars: 0,
            followers: 0,
            langs: vec!["C<&>\"x".into()],
        };
        let out = render(&s);
        assert!(!out.contains("C<&>"), "lang names must be escaped");
        assert!(out.contains("C&lt;&amp;&gt;&quot;x"));
    }

    #[test]
    fn empty_langs_render_an_em_dash() {
        let s = Stats {
            repos: 1,
            stars: 2,
            followers: 3,
            langs: vec![],
        };
        assert!(render(&s).contains('\u{2014}'));
    }
}
