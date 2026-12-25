use crate::registry;
use readme_stuff_config::{
    CanvasChoice, ColorChoice, Config, FontChoice, ThemeChoice, mosaic_file_name,
};
use readme_stuff_draw::{
    Align, Canvas, ColorScheme, DEFAULT_HEIGHT, Font, Theme, Tile, Tint, compose, parse_lines,
    render_text_card,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum WidgetOutcome {
    Written { id: String, path: PathBuf },

    Skipped { id: String, reason: String },

    Error { id: String, reason: String },
}

#[derive(Debug, Clone)]
pub enum TextCardOutcome {
    Written(PathBuf),
    Skipped(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub struct BuildOutput {
    pub out_dir: PathBuf,
    pub widgets: Vec<WidgetOutcome>,
    pub mosaic_path: Option<PathBuf>,
    pub text_card: Option<TextCardOutcome>,
    pub source_errors: Vec<(&'static str, String)>,
    pub notes: Vec<String>,
}

fn notes(p: &readme_stuff_aggregator::models::UserProfile) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(g) = &p.github {
        let c = &g.contributions;
        let visible: u32 = c.commits_by_language.values().sum();
        out.push(format!(
            "github commits: {} total, {} in visible repos, {} restricted (private, not visible to token)",
            c.total_commits, visible, c.restricted_contributions
        ));
    }
    out
}

fn source_errors(s: &readme_stuff_aggregator::models::SourceStatus) -> Vec<(&'static str, String)> {
    [
        ("github", &s.github),
        ("codeforces", &s.codeforces),
        ("codewars", &s.codewars),
        ("leetcode", &s.leetcode),
        ("visitors", &s.visitors),
        ("commit_streak", &s.commit_streak),
        ("engagement", &s.engagement),
    ]
    .into_iter()
    .filter_map(|(name, r)| match r {
        Err(e) if e != readme_stuff_aggregator::profile::NOT_SELECTED => Some((name, e.clone())),
        _ => None,
    })
    .collect()
}

pub fn draw_theme(
    theme: ThemeChoice,
    color: ColorChoice,
    canvas: CanvasChoice,
    font: FontChoice,
) -> Theme {
    Theme {
        scheme: match theme {
            ThemeChoice::Matrix => ColorScheme::Matrix,
            ThemeChoice::BloodyMary => ColorScheme::BloodyMary,
            ThemeChoice::Winter => ColorScheme::Winter,
        },
        font: match font {
            FontChoice::Monospace => Font::Monospace,
        },
        tint: match color {
            ColorChoice::Green => Tint::Green,
            ColorChoice::Cyan => Tint::Cyan,
            ColorChoice::Blue => Tint::Blue,
            ColorChoice::Purple => Tint::Purple,
            ColorChoice::Pink => Tint::Pink,
            ColorChoice::Red => Tint::Red,
            ColorChoice::Orange => Tint::Orange,
            ColorChoice::Yellow => Tint::Yellow,
            ColorChoice::White => Tint::White,
            ColorChoice::Rainbow => Tint::Rainbow,
        },
        canvas: match canvas {
            CanvasChoice::Auto => Canvas::Auto,
            CanvasChoice::Dark => Canvas::Dark,
            CanvasChoice::Black => Canvas::Black,
            CanvasChoice::White => Canvas::White,
            CanvasChoice::Ice => Canvas::Ice,
            CanvasChoice::Teal => Canvas::Teal,
            CanvasChoice::Navy => Canvas::Navy,
            CanvasChoice::Wine => Canvas::Wine,
            CanvasChoice::Forest => Canvas::Forest,
            CanvasChoice::Plum => Canvas::Plum,
        },
    }
}

fn needed_credentials(cfg: &Config) -> HashSet<readme_stuff_config::Credential> {
    let available = cfg.profile.available_credentials();
    let mut needed = HashSet::new();
    for row in &cfg.layout.rows {
        for placed in &row.widgets {
            if let Some(spec) = registry::find(&placed.id) {
                needed.extend(spec.requires.credentials_to_fetch(&available));
            }
        }
    }
    needed
}

fn write_svg(dir: &Path, name: &str, content: &str) -> Result<PathBuf, String> {
    let path = dir.join(name);
    std::fs::write(&path, content).map_err(|e| format!("writing {name}: {e}"))?;
    Ok(path)
}

pub async fn build(cfg: &Config, out_dir: &Path) -> Result<BuildOutput, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("cannot create output dir: {e}"))?;

    let needed = needed_credentials(cfg);
    let profile =
        readme_stuff_aggregator::profile::build_profile_selective(&cfg.profile, &needed).await;
    let theme = draw_theme(cfg.theme, cfg.color, cfg.canvas, cfg.font);

    let mut outcomes = Vec::new();
    let mut row_svgs: Vec<String> = Vec::new();
    let mut row_heights: Vec<u32> = Vec::new();

    for row in &cfg.layout.rows {
        let mut rendered: Vec<(&readme_stuff_config::PlacedWidget, String, (u32, u32))> =
            Vec::new();

        for placed in &row.widgets {
            let Some(spec) = registry::find(&placed.id) else {
                outcomes.push(WidgetOutcome::Error {
                    id: placed.id.clone(),
                    reason: "no widget with this id in the registry".to_string(),
                });
                continue;
            };

            match (spec.render)(&profile, theme) {
                Some(svg) => {
                    let path = write_svg(out_dir, &format!("{}-dark.svg", spec.id), &svg)?;
                    outcomes.push(WidgetOutcome::Written {
                        id: spec.id.to_string(),
                        path,
                    });
                    rendered.push((placed, svg, spec.size));
                }
                None => outcomes.push(WidgetOutcome::Skipped {
                    id: spec.id.to_string(),
                    reason: "no data available for this source".to_string(),
                }),
            }
        }

        if rendered.is_empty() {
            continue;
        }

        let row_h = rendered
            .iter()
            .map(|(p, _, size)| p.y + size.1)
            .max()
            .unwrap_or(0);
        let tiles: Vec<Tile> = rendered
            .iter()
            .map(|(p, svg, _)| Tile {
                svg,
                x: p.x,
                y: p.y,
            })
            .collect();
        let row_svg = compose(cfg.layout.canvas_width, row_h, theme, &tiles)?;
        write_svg(
            out_dir,
            &format!("row-{}.svg", row_svgs.len() + 1),
            &row_svg,
        )?;
        row_svgs.push(row_svg);
        row_heights.push(row_h);
    }

    let (text_card, text_card_svg) = build_text_card(cfg, out_dir, theme);

    let mosaic_path = if row_svgs.is_empty() && text_card_svg.is_none() {
        None
    } else {
        let mut y = 0u32;
        let mut mosaic_tiles: Vec<Tile> = Vec::new();

        if let Some(svg) = text_card_svg.as_deref() {
            let h = svg_declared_height(svg).unwrap_or(0);
            mosaic_tiles.push(Tile { svg, x: 0, y });
            y += h;
        }

        for (svg, h) in row_svgs.iter().zip(row_heights.iter()) {
            mosaic_tiles.push(Tile { svg, x: 0, y });
            y += h;
        }

        let mosaic = compose(cfg.layout.canvas_width, y, theme, &mosaic_tiles)?;
        let name = mosaic_file_name(cfg.theme, cfg.color, cfg.canvas);
        Some(write_svg(out_dir, &name, &mosaic)?)
    };

    Ok(BuildOutput {
        out_dir: out_dir.to_path_buf(),
        widgets: outcomes,
        mosaic_path,
        text_card,
        source_errors: source_errors(&profile.sources),
        notes: notes(&profile),
    })
}

fn svg_declared_height(svg: &str) -> Option<u32> {
    let marker = "height=\"";
    let start = svg.find(marker)? + marker.len();
    let end = svg[start..].find('"')? + start;
    svg[start..end].parse().ok()
}

fn build_text_card(
    cfg: &Config,
    out_dir: &Path,
    theme: Theme,
) -> (Option<TextCardOutcome>, Option<String>) {
    let Some(path) = cfg.text_card.file.as_ref() else {
        return (None, None);
    };

    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            return (
                Some(TextCardOutcome::Error(format!("cannot read {path}: {e}"))),
                None,
            );
        }
    };

    let lines = parse_lines(&content);
    if lines.is_empty() {
        return (
            Some(TextCardOutcome::Skipped(format!("no text lines in {path}"))),
            None,
        );
    }

    let align_str = cfg.text_card.align.as_deref().unwrap_or("left");
    let align = Align::parse(align_str, cfg.text_card.centered).unwrap_or(Align::DEFAULT);
    let width = cfg.text_card.width.unwrap_or(cfg.layout.canvas_width);
    let height = cfg.text_card.height.unwrap_or(DEFAULT_HEIGHT);
    let name = cfg
        .text_card
        .output
        .as_deref()
        .unwrap_or("greeting-dark.svg");

    let svg = render_text_card(&lines, align, theme, width, height);
    match write_svg(out_dir, name, &svg) {
        Ok(p) => (Some(TextCardOutcome::Written(p)), Some(svg)),
        Err(e) => (Some(TextCardOutcome::Error(e)), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use readme_stuff_config::{Layout, PlacedWidget, ProfileConfig, Row};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "readme-stuff-catalog-test-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[tokio::test]
    async fn empty_layout_produces_no_files_and_no_mosaic() {
        let cfg = Config {
            profile: ProfileConfig::default(),
            theme: ThemeChoice::Matrix,
            layout: Layout {
                canvas_width: 990,
                rows: vec![],
            },
            ..Default::default()
        };
        let dir = temp_dir("empty");
        let out = build(&cfg, &dir)
            .await
            .expect("build should not error on an empty layout");
        assert!(out.widgets.is_empty());
        assert!(out.mosaic_path.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn unconfigured_source_is_skipped_not_errored() {
        let cfg = Config {
            profile: ProfileConfig::default(),
            theme: ThemeChoice::Matrix,
            layout: Layout {
                canvas_width: 990,
                rows: vec![Row {
                    widgets: vec![PlacedWidget {
                        id: "cf-rating".to_string(),
                        x: 0,
                        y: 0,
                    }],
                }],
            },
            ..Default::default()
        };
        let dir = temp_dir("skip");
        let out = build(&cfg, &dir).await.expect("build should not error");
        assert_eq!(out.widgets.len(), 1);
        assert!(matches!(&out.widgets[0], WidgetOutcome::Skipped { id, .. } if id == "cf-rating"));
        assert!(out.mosaic_path.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn unknown_widget_id_is_reported_as_error() {
        let cfg = Config {
            profile: ProfileConfig::default(),
            theme: ThemeChoice::Matrix,
            layout: Layout {
                canvas_width: 990,
                rows: vec![Row {
                    widgets: vec![PlacedWidget {
                        id: "does-not-exist".to_string(),
                        x: 0,
                        y: 0,
                    }],
                }],
            },
            ..Default::default()
        };
        let dir = temp_dir("unknown");
        let out = build(&cfg, &dir).await.expect("build should not error");
        assert!(
            matches!(&out.widgets[0], WidgetOutcome::Error { id, .. } if id == "does-not-exist")
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn no_text_card_configured_yields_no_outcome() {
        let cfg = Config {
            profile: ProfileConfig::default(),
            theme: ThemeChoice::Matrix,
            layout: Layout {
                canvas_width: 990,
                rows: vec![],
            },
            ..Default::default()
        };
        let dir = temp_dir("text-card-none");
        let out = build(&cfg, &dir).await.expect("build should not error");
        assert!(out.text_card.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn configured_text_card_is_rendered_alongside_widgets() {
        let dir = temp_dir("text-card-written");
        let text_path = dir.join("greeting.txt");
        std::fs::write(&text_path, "hello there(20)\n").unwrap();

        let cfg = Config {
            profile: ProfileConfig::default(),
            theme: ThemeChoice::Matrix,
            color: ColorChoice::Green,
            canvas: CanvasChoice::Auto,
            font: readme_stuff_config::FontChoice::default(),
            layout: Layout {
                canvas_width: 990,
                rows: vec![],
            },
            text_card: readme_stuff_config::TextCardConfig {
                file: Some(text_path.display().to_string()),
                ..Default::default()
            },
        };
        let out = build(&cfg, &dir).await.expect("build should not error");
        match out.text_card {
            Some(TextCardOutcome::Written(path)) => {
                assert!(path.exists());
                assert_eq!(path.file_name().unwrap(), "greeting-dark.svg");
            }
            other => panic!("expected a written text card, got {other:?}"),
        }
        let mosaic = out
            .mosaic_path
            .expect("a lone text card should still produce a mosaic");
        assert_eq!(
            mosaic.file_name().unwrap(),
            "profile-mosaic_matrix_green.svg"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn missing_text_card_file_is_reported_as_an_error() {
        let dir = temp_dir("text-card-missing");
        let cfg = Config {
            profile: ProfileConfig::default(),
            theme: ThemeChoice::Matrix,
            color: ColorChoice::Green,
            canvas: CanvasChoice::Auto,
            font: readme_stuff_config::FontChoice::default(),
            layout: Layout {
                canvas_width: 990,
                rows: vec![],
            },
            text_card: readme_stuff_config::TextCardConfig {
                file: Some(dir.join("does-not-exist.txt").display().to_string()),
                ..Default::default()
            },
        };
        let out = build(&cfg, &dir).await.expect("build should not error");
        assert!(matches!(out.text_card, Some(TextCardOutcome::Error(_))));
        std::fs::remove_dir_all(&dir).ok();
    }
}
