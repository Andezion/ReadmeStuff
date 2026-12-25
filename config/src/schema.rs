use crate::credential::Credential;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct ProfileConfig {
    pub github_login: Option<String>,
    pub github_token_env: Option<String>,
    pub codeforces_handle: Option<String>,
    pub codewars_username: Option<String>,
    pub leetcode_username: Option<String>,
    pub linkedin_name: Option<String>,
    pub linkedin_url: Option<String>,
}

impl ProfileConfig {
    pub fn available_credentials(&self) -> std::collections::HashSet<Credential> {
        let mut set = std::collections::HashSet::new();
        if self.github_login.is_some() && self.github_token_env.is_some() {
            set.insert(Credential::GitHubLogin);
            set.insert(Credential::GitHubToken);
        }
        if self.codeforces_handle.is_some() {
            set.insert(Credential::CodeforcesHandle);
        }
        if self.codewars_username.is_some() {
            set.insert(Credential::CodewarsUsername);
        }
        if self.leetcode_username.is_some() {
            set.insert(Credential::LeetcodeUsername);
        }
        if self.linkedin_url.is_some() {
            set.insert(Credential::LinkedIn);
        }
        set
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeChoice {
    #[default]
    Matrix,
    BloodyMary,
    Winter,
}

impl ThemeChoice {
    pub const ALL: [ThemeChoice; 3] = [
        ThemeChoice::Matrix,
        ThemeChoice::BloodyMary,
        ThemeChoice::Winter,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            ThemeChoice::Matrix => "matrix",
            ThemeChoice::BloodyMary => "bloody-mary",
            ThemeChoice::Winter => "winter",
        }
    }

    pub fn signature_color(self) -> ColorChoice {
        match self {
            ThemeChoice::Matrix => ColorChoice::Green,
            ThemeChoice::BloodyMary => ColorChoice::Red,
            ThemeChoice::Winter => ColorChoice::Blue,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ColorChoice {
    #[default]
    Green,
    Cyan,
    Blue,
    Purple,
    Pink,
    Red,
    Orange,
    Yellow,
    White,
    Rainbow,
}

impl ColorChoice {
    pub const ALL: [ColorChoice; 10] = [
        ColorChoice::Green,
        ColorChoice::Cyan,
        ColorChoice::Blue,
        ColorChoice::Purple,
        ColorChoice::Pink,
        ColorChoice::Red,
        ColorChoice::Orange,
        ColorChoice::Yellow,
        ColorChoice::White,
        ColorChoice::Rainbow,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            ColorChoice::Green => "green",
            ColorChoice::Cyan => "cyan",
            ColorChoice::Blue => "blue",
            ColorChoice::Purple => "purple",
            ColorChoice::Pink => "pink",
            ColorChoice::Red => "red",
            ColorChoice::Orange => "orange",
            ColorChoice::Yellow => "yellow",
            ColorChoice::White => "white",
            ColorChoice::Rainbow => "rainbow",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CanvasChoice {
    #[default]
    Auto,
    Dark,
    Black,
    White,
    Ice,
    Teal,
    Navy,
    Wine,
    Forest,
    Plum,
}

impl CanvasChoice {
    pub const ALL: [CanvasChoice; 10] = [
        CanvasChoice::Auto,
        CanvasChoice::Dark,
        CanvasChoice::Black,
        CanvasChoice::White,
        CanvasChoice::Ice,
        CanvasChoice::Teal,
        CanvasChoice::Navy,
        CanvasChoice::Wine,
        CanvasChoice::Forest,
        CanvasChoice::Plum,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            CanvasChoice::Auto => "auto",
            CanvasChoice::Dark => "dark",
            CanvasChoice::Black => "black",
            CanvasChoice::White => "white",
            CanvasChoice::Ice => "ice",
            CanvasChoice::Teal => "teal",
            CanvasChoice::Navy => "navy",
            CanvasChoice::Wine => "wine",
            CanvasChoice::Forest => "forest",
            CanvasChoice::Plum => "plum",
        }
    }
}

pub fn mosaic_file_name(theme: ThemeChoice, color: ColorChoice, canvas: CanvasChoice) -> String {
    let (theme, color) = (theme.slug(), color.slug());
    match canvas {
        CanvasChoice::Auto => format!("profile-mosaic_{theme}_{color}.svg"),
        _ => format!("profile-mosaic_{theme}_{color}_{}.svg", canvas.slug()),
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FontChoice {
    #[default]
    Monospace,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlacedWidget {
    pub id: String,
    #[serde(default)]
    pub x: u32,
    #[serde(default)]
    pub y: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Row {
    pub widgets: Vec<PlacedWidget>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Layout {
    pub canvas_width: u32,
    pub rows: Vec<Row>,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            canvas_width: 990,
            rows: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct TextCardConfig {
    pub file: Option<String>,
    pub output: Option<String>,
    pub align: Option<String>,
    pub centered: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Config {
    pub profile: ProfileConfig,
    pub theme: ThemeChoice,
    pub color: ColorChoice,
    pub canvas: CanvasChoice,
    pub font: FontChoice,
    pub layout: Layout,
    pub text_card: TextCardConfig,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mosaic_name_carries_theme_and_color() {
        assert_eq!(
            mosaic_file_name(ThemeChoice::Matrix, ColorChoice::Green, CanvasChoice::Auto),
            "profile-mosaic_matrix_green.svg"
        );
        assert_eq!(
            mosaic_file_name(ThemeChoice::BloodyMary, ColorChoice::Red, CanvasChoice::Black),
            "profile-mosaic_bloody-mary_red_black.svg"
        );
    }

    #[test]
    fn slugs_match_serde_names() {
        for color in ColorChoice::ALL {
            let toml = toml::to_string(&Config {
                color,
                ..Default::default()
            })
            .unwrap();
            assert!(toml.contains(&format!("color = \"{}\"", color.slug())));
        }
        for canvas in CanvasChoice::ALL {
            let toml = toml::to_string(&Config {
                canvas,
                ..Default::default()
            })
            .unwrap();
            assert!(toml.contains(&format!("canvas = \"{}\"", canvas.slug())));
        }
        for theme in ThemeChoice::ALL {
            let toml = toml::to_string(&Config {
                theme,
                ..Default::default()
            })
            .unwrap();
            assert!(toml.contains(&format!("theme = \"{}\"", theme.slug())));
        }
    }

    #[test]
    fn config_without_color_defaults_to_green() {
        let cfg: Config = toml::from_str("theme = \"matrix\"").unwrap();
        assert_eq!(cfg.color, ColorChoice::Green);
        assert_eq!(cfg.canvas, CanvasChoice::Auto);
    }
}
