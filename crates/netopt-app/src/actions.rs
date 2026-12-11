use gpui::{App, KeyBinding, actions};

actions!(
    netopt,
    [
        RefreshTelemetry,
        NavigateDashboard,
        NavigateOptimizations,
        NavigateDnsBench,
        NavigateAudit,
        NavigateSettings,
        ToggleTheme,
        ToggleDryRun,
        DismissModal,
        QuitApp,
    ]
);

/// Registers global Windows keyboard shortcuts into GPUI's keymap.
pub fn bind_default_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-r", RefreshTelemetry, None),
        KeyBinding::new("ctrl-1", NavigateDashboard, None),
        KeyBinding::new("ctrl-2", NavigateOptimizations, None),
        KeyBinding::new("ctrl-3", NavigateDnsBench, None),
        KeyBinding::new("ctrl-4", NavigateAudit, None),
        KeyBinding::new("ctrl-5", NavigateSettings, None),
        KeyBinding::new("ctrl-t", ToggleTheme, None),
        KeyBinding::new("ctrl-d", ToggleDryRun, None),
        KeyBinding::new("escape", DismissModal, None),
        KeyBinding::new("ctrl-q", QuitApp, None),
    ]);
}
