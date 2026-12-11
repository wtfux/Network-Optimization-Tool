use gpui::{App, Global, Hsla, WindowBackgroundAppearance, rgba};

/// All 4 official Catppuccin color scheme flavors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatppuccinFlavor {
    Mocha,
    Macchiato,
    Frappe,
    Latte,
}

impl CatppuccinFlavor {
    pub const ALL: &'static [Self] = &[Self::Mocha, Self::Macchiato, Self::Frappe, Self::Latte];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mocha => "Mocha",
            Self::Macchiato => "Macchiato",
            Self::Frappe => "Frappé",
            Self::Latte => "Latte",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Mocha => "Deep soothing dark",
            Self::Macchiato => "Medium contrast dark",
            Self::Frappe => "Muted soft dark",
            Self::Latte => "Crisp pastel light",
        }
    }

    pub fn is_light(self) -> bool {
        self == Self::Latte
    }

    pub fn next(self) -> Self {
        match self {
            Self::Mocha => Self::Macchiato,
            Self::Macchiato => Self::Frappe,
            Self::Frappe => Self::Latte,
            Self::Latte => Self::Mocha,
        }
    }

    /// Official Catppuccin color tokens for each flavor (24-bit RGB hex).
    pub const fn palette(self) -> CatppuccinPalette {
        match self {
            Self::Mocha => CatppuccinPalette {
                mauve: 0xCBA6F7,
                red: 0xF38BA8,
                yellow: 0xF9E2AF,
                green: 0xA6E3A1,
                text: 0xCDD6F4,
                subtext0: 0xA6ADC8,
                overlay1: 0x7F849C,
                overlay0: 0x6C7086,
                surface2: 0x585B70,
                surface1: 0x45475A,
                surface0: 0x313244,
                base: 0x1E1E2E,
                mantle: 0x181825,
                crust: 0x11111B,
            },
            Self::Macchiato => CatppuccinPalette {
                mauve: 0xC6A0F6,
                red: 0xED8796,
                yellow: 0xEED49F,
                green: 0xA6DA95,
                text: 0xCAD3F5,
                subtext0: 0xA5ADCB,
                overlay1: 0x8087A2,
                overlay0: 0x6E738D,
                surface2: 0x5B6078,
                surface1: 0x494D64,
                surface0: 0x363A4F,
                base: 0x24273A,
                mantle: 0x1E2030,
                crust: 0x181926,
            },
            Self::Frappe => CatppuccinPalette {
                mauve: 0xCA9EE6,
                red: 0xE78284,
                yellow: 0xE5C890,
                green: 0xA6D189,
                text: 0xC6D0F5,
                subtext0: 0xA5ADCE,
                overlay1: 0x838BA7,
                overlay0: 0x737994,
                surface2: 0x626880,
                surface1: 0x51576D,
                surface0: 0x414559,
                base: 0x303446,
                mantle: 0x292C3C,
                crust: 0x232634,
            },
            Self::Latte => CatppuccinPalette {
                mauve: 0x8839EF,
                red: 0xD20F39,
                yellow: 0xDF8E1D,
                green: 0x40A02B,
                text: 0x4C4F69,
                subtext0: 0x6C6F85,
                overlay1: 0x8C8FA1,
                overlay0: 0x9CA0B0,
                surface2: 0xACB0BE,
                surface1: 0xBCC0CC,
                surface0: 0xCCD0DA,
                base: 0xEFF1F5,
                mantle: 0xE6E9EF,
                crust: 0xDCE0E8,
            },
        }
    }
}

/// Core Catppuccin color specification for a single flavor.
#[derive(Debug, Clone, Copy)]
pub struct CatppuccinPalette {
    pub mauve: u32,
    pub red: u32,
    pub yellow: u32,
    pub green: u32,
    pub text: u32,
    pub subtext0: u32,
    pub overlay1: u32,
    pub overlay0: u32,
    pub surface2: u32,
    pub surface1: u32,
    pub surface0: u32,
    pub base: u32,
    pub mantle: u32,
    pub crust: u32,
}

/// Windows 11 DWM backdrop surface material exposed natively through GPUI 0.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropMaterial {
    Mica,
    MicaAlt,
    Opaque,
}

impl BackdropMaterial {
    pub fn to_gpui(self) -> WindowBackgroundAppearance {
        match self {
            Self::Mica => WindowBackgroundAppearance::MicaBackdrop,
            Self::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
            Self::Opaque => WindowBackgroundAppearance::Opaque,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mica => "Windows 11 Mica",
            Self::MicaAlt => "Windows 11 Mica Alt",
            Self::Opaque => "Solid Opaque",
        }
    }
}

/// Semantic Catppuccin GPUI Theme registered as a [`Global`] in the app context.
#[derive(Debug, Clone)]
pub struct AppTheme {
    pub flavor: CatppuccinFlavor,
    pub backdrop: BackdropMaterial,

    // Window & layout surfaces (alpha-calibrated so Windows 11 Mica subtly bleeds through)
    pub app_bg: Hsla,
    pub titlebar_bg: Hsla,
    pub sidebar_bg: Hsla,
    pub surface: Hsla,
    pub surface_elevated: Hsla,
    pub surface_hover: Hsla,
    pub surface_active: Hsla,

    // Borders & hairlines
    pub border: Hsla,
    pub border_subtle: Hsla,
    #[allow(dead_code)]
    pub border_focus: Hsla,

    // Typography
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub text_on_accent: Hsla,

    // Semantic brand & status tokens
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_soft: Hsla,
    pub accent_border: Hsla,

    pub success: Hsla,
    pub success_soft: Hsla,
    pub success_border: Hsla,

    pub warning: Hsla,
    pub warning_soft: Hsla,
    pub warning_border: Hsla,

    pub danger: Hsla,
    pub danger_hover: Hsla,
    pub danger_soft: Hsla,
    pub danger_border: Hsla,

    pub modal_scrim: Hsla,
}

impl Global for AppTheme {}

impl AppTheme {
    pub fn build(flavor: CatppuccinFlavor, backdrop: BackdropMaterial) -> Self {
        let p = flavor.palette();
        let mica = backdrop != BackdropMaterial::Opaque;
        let is_light = flavor.is_light();

        let accent: Hsla = hex_alpha(p.mauve, 0xFF);
        let accent_hover = if is_light {
            Hsla {
                l: (accent.l - 0.06).clamp(0.0, 1.0),
                ..accent
            }
        } else {
            Hsla {
                l: (accent.l + 0.06).clamp(0.0, 1.0),
                ..accent
            }
        };

        let danger: Hsla = hex_alpha(p.red, 0xFF);
        let danger_hover = if is_light {
            Hsla {
                l: (danger.l - 0.06).clamp(0.0, 1.0),
                ..danger
            }
        } else {
            Hsla {
                l: (danger.l + 0.05).clamp(0.0, 1.0),
                ..danger
            }
        };

        let (surface, surface_elevated, surface_hover, surface_active) = if is_light {
            (
                hex_alpha(0xFFFFFF, 0xF5),
                hex_alpha(p.base, 0xFA),
                hex_alpha(p.mantle, 0xFF),
                hex_alpha(p.surface0, 0xFF),
            )
        } else {
            (
                hex_alpha(p.mantle, 0xF0),
                hex_alpha(p.surface0, 0xF5),
                hex_alpha(p.surface1, 0xFF),
                hex_alpha(p.surface2, 0xFF),
            )
        };

        Self {
            flavor,
            backdrop,

            app_bg: hex_alpha(p.base, if mica { 0xDD } else { 0xFF }),
            titlebar_bg: hex_alpha(p.crust, if mica { 0xD2 } else { 0xFF }),
            sidebar_bg: hex_alpha(p.mantle, if mica { 0xCC } else { 0xFF }),
            surface,
            surface_elevated,
            surface_hover,
            surface_active,

            border: hex_alpha(p.surface1, 0xC8),
            border_subtle: hex_alpha(p.surface0, 0x99),
            border_focus: hex_alpha(p.mauve, 0xB8),

            text_primary: hex_alpha(p.text, 0xFF),
            text_secondary: hex_alpha(p.subtext0, 0xFF),
            text_muted: hex_alpha(if is_light { p.overlay1 } else { p.overlay0 }, 0xFF),
            text_on_accent: if is_light {
                hex_alpha(0xFFFFFF, 0xFF)
            } else {
                hex_alpha(p.crust, 0xFF)
            },

            accent,
            accent_hover,
            accent_soft: hex_alpha(p.mauve, if is_light { 0x1E } else { 0x24 }),
            accent_border: hex_alpha(p.mauve, if is_light { 0x55 } else { 0x5E }),

            success: hex_alpha(p.green, 0xFF),
            success_soft: hex_alpha(p.green, if is_light { 0x1E } else { 0x22 }),
            success_border: hex_alpha(p.green, if is_light { 0x55 } else { 0x58 }),

            warning: hex_alpha(p.yellow, 0xFF),
            warning_soft: hex_alpha(p.yellow, 0x22),
            warning_border: hex_alpha(p.yellow, 0x58),

            danger,
            danger_hover,
            danger_soft: hex_alpha(p.red, if is_light { 0x1C } else { 0x22 }),
            danger_border: hex_alpha(p.red, if is_light { 0x52 } else { 0x58 }),

            modal_scrim: hex_alpha(p.crust, if is_light { 0x80 } else { 0xBF }),
        }
    }

    pub fn current(cx: &App) -> &Self {
        cx.global::<Self>()
    }
}

/// Converts a 24-bit RGB hex value + 8-bit alpha channel into a GPUI [`Hsla`].
pub fn hex_alpha(rgb24: u32, alpha: u8) -> Hsla {
    rgba((rgb24 << 8) | u32::from(alpha)).into()
}
