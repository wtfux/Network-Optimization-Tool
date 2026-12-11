use gpui::{App, Global, Hsla, WindowBackgroundAppearance, rgba};

/// Visual theme polarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    ObsidianDark,
    MicaDaylight,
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

/// Semantic Fluent-inspired GPUI Theme registered as a [`Global`] in the app context.
#[derive(Debug, Clone)]
pub struct AppTheme {
    pub mode: ThemeMode,
    pub backdrop: BackdropMaterial,

    // Window & layout surfaces (alpha-tuned so Windows 11 Mica subtly bleeds through)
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
    pub fn obsidian_dark(backdrop: BackdropMaterial) -> Self {
        let mica = backdrop != BackdropMaterial::Opaque;
        Self {
            mode: ThemeMode::ObsidianDark,
            backdrop,
            app_bg: if mica { rgba(0x0B0F17D9).into() } else { rgba(0x0B0F17FF).into() },
            titlebar_bg: if mica { rgba(0x090D14C8).into() } else { rgba(0x090D14FF).into() },
            sidebar_bg: if mica { rgba(0x0E131DC4).into() } else { rgba(0x0E131DFF).into() },
            surface: rgba(0x131926F2).into(),
            surface_elevated: rgba(0x1A2233FA).into(),
            surface_hover: rgba(0x212B40FF).into(),
            surface_active: rgba(0x28354FFF).into(),

            border: rgba(0xFFFFFF18).into(),
            border_subtle: rgba(0xFFFFFF0D).into(),
            border_focus: rgba(0x38BDF8B0).into(),

            text_primary: rgba(0xF1F5F9FF).into(),
            text_secondary: rgba(0x94A3B8FF).into(),
            text_muted: rgba(0x64748BFF).into(),
            text_on_accent: rgba(0x04111CFF).into(),

            accent: rgba(0x38BDF8FF).into(),
            accent_hover: rgba(0x7DD3FCFF).into(),
            accent_soft: rgba(0x38BDF81F).into(),
            accent_border: rgba(0x38BDF84D).into(),

            success: rgba(0x34D399FF).into(),
            success_soft: rgba(0x10B9811F).into(),
            success_border: rgba(0x10B9814D).into(),

            warning: rgba(0xFBBF24FF).into(),
            warning_soft: rgba(0xF59E0B1F).into(),
            warning_border: rgba(0xF59E0B4D).into(),

            danger: rgba(0xFB7185FF).into(),
            danger_hover: rgba(0xFDA4AFFF).into(),
            danger_soft: rgba(0xF43F5E1F).into(),
            danger_border: rgba(0xF43F5E4D).into(),

            modal_scrim: rgba(0x020617B8).into(),
        }
    }

    pub fn mica_daylight(backdrop: BackdropMaterial) -> Self {
        let mica = backdrop != BackdropMaterial::Opaque;
        Self {
            mode: ThemeMode::MicaDaylight,
            backdrop,
            app_bg: if mica { rgba(0xF4F7FBE0).into() } else { rgba(0xF4F7FBFF).into() },
            titlebar_bg: if mica { rgba(0xEEF2F7CC).into() } else { rgba(0xEEF2F7FF).into() },
            sidebar_bg: if mica { rgba(0xE9EEF6CC).into() } else { rgba(0xE9EEF6FF).into() },
            surface: rgba(0xFFFFFFFA).into(),
            surface_elevated: rgba(0xF8FAFCFF).into(),
            surface_hover: rgba(0xEFF4FAFF).into(),
            surface_active: rgba(0xE2EAF4FF).into(),

            border: rgba(0x0F172A1C).into(),
            border_subtle: rgba(0x0F172A0F).into(),
            border_focus: rgba(0x0284C7B0).into(),

            text_primary: rgba(0x0F172AFF).into(),
            text_secondary: rgba(0x475569FF).into(),
            text_muted: rgba(0x64748BFF).into(),
            text_on_accent: rgba(0xFFFFFFFF).into(),

            accent: rgba(0x0284C7FF).into(),
            accent_hover: rgba(0x0369A1FF).into(),
            accent_soft: rgba(0x0284C718).into(),
            accent_border: rgba(0x0284C745).into(),

            success: rgba(0x059669FF).into(),
            success_soft: rgba(0x05966916).into(),
            success_border: rgba(0x05966940).into(),

            warning: rgba(0xD97706FF).into(),
            warning_soft: rgba(0xD9770618).into(),
            warning_border: rgba(0xD9770640).into(),

            danger: rgba(0xE11D48FF).into(),
            danger_hover: rgba(0xBE123CFF).into(),
            danger_soft: rgba(0xE11D4816).into(),
            danger_border: rgba(0xE11D4840).into(),

            modal_scrim: rgba(0x0F172A7A).into(),
        }
    }

    pub fn build(mode: ThemeMode, backdrop: BackdropMaterial) -> Self {
        match mode {
            ThemeMode::ObsidianDark => Self::obsidian_dark(backdrop),
            ThemeMode::MicaDaylight => Self::mica_daylight(backdrop),
        }
    }

    pub fn current(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn is_dark(&self) -> bool {
        self.mode == ThemeMode::ObsidianDark
    }
}
