use crate::actions::{
    CycleTheme, DismissModal, NavigateAudit, NavigateDashboard, NavigateDnsBench,
    NavigateOptimizations, NavigateSettings, QuitApp, RefreshTelemetry, ToggleDryRun,
};
use crate::components::{
    ScrollAreaState, render_modal_overlay, render_palette_popover, render_sidebar, render_titlebar,
    render_toasts,
};
use crate::state::{AppStore, Route};
use crate::theme::{AppTheme, CatppuccinFlavor};
use crate::views::{audit, dashboard, dns_bench, optimizations, settings};
use gpui::{Context, Entity, FocusHandle, IntoElement, Render, Subscription, Window, div, prelude::*};

/// Root GPUI view hosting the frameless titlebar, navigation rail, active route view,
/// modal overlay layer, toast stack, and global action handlers.
pub struct NetOptShell {
    store: Entity<AppStore>,
    focus_handle: FocusHandle,
    _store_sub: Subscription,
    palette_open: bool,
    dashboard_scroll: ScrollAreaState,
    optimizations_scroll: ScrollAreaState,
    dns_scroll: ScrollAreaState,
    audit_scroll: ScrollAreaState,
    audit_log_scroll: ScrollAreaState,
    settings_scroll: ScrollAreaState,
    report_scroll: ScrollAreaState,
}

impl NetOptShell {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        // Reactively re-render shell whenever `AppStore` notifies state changes
        let store_sub = cx.observe(&store, |_, _, cx| cx.notify());

        // Trigger initial background telemetry scan immediately on window launch
        store.update(cx, |s, cx| s.refresh_telemetry(cx));

        Self {
            store,
            focus_handle,
            _store_sub: store_sub,
            palette_open: false,
            dashboard_scroll: ScrollAreaState::new(),
            optimizations_scroll: ScrollAreaState::new(),
            dns_scroll: ScrollAreaState::new(),
            audit_scroll: ScrollAreaState::new(),
            audit_log_scroll: ScrollAreaState::new(),
            settings_scroll: ScrollAreaState::new(),
            report_scroll: ScrollAreaState::new(),
        }
    }

    pub fn toggle_palette_popover(&mut self, cx: &mut Context<Self>) {
        self.palette_open = !self.palette_open;
        cx.notify();
    }

    pub fn close_palette_popover(&mut self, cx: &mut Context<Self>) {
        if self.palette_open {
            self.palette_open = false;
            cx.notify();
        }
    }

    pub fn set_flavor(
        &mut self,
        flavor: CatppuccinFlavor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let backdrop = AppTheme::current(cx).backdrop;
        cx.set_global(AppTheme::build(flavor, backdrop));
        window.refresh();
        cx.notify();
    }

    pub fn cycle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = AppTheme::current(cx);
        let next_flavor = current.flavor.next();
        let backdrop = current.backdrop;
        cx.set_global(AppTheme::build(next_flavor, backdrop));
        window.refresh();
        cx.notify();
    }
}

impl Render for NetOptShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = AppTheme::current(cx).clone();
        let route = self.store.read(cx).route;

        let active_page = match route {
            Route::Dashboard => {
                dashboard::render_dashboard(&self.store, self.dashboard_scroll.clone(), cx)
                    .into_any_element()
            }
            Route::Optimizations => optimizations::render_optimizations(
                &self.store,
                self.optimizations_scroll.clone(),
                cx,
            )
            .into_any_element(),
            Route::DnsBench => {
                dns_bench::render_dns_bench(&self.store, self.dns_scroll.clone(), cx)
                    .into_any_element()
            }
            Route::Audit => audit::render_audit(
                &self.store,
                self.audit_scroll.clone(),
                self.audit_log_scroll.clone(),
                cx,
            )
            .into_any_element(),
            Route::Settings => {
                settings::render_settings(&self.store, self.settings_scroll.clone(), cx)
                    .into_any_element()
            }
        };

        div()
            .id("netopt-shell")
            .track_focus(&self.focus_handle)
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.app_bg)
            .text_color(theme.text_primary)
            .font_family("Segoe UI")
            // Wire global GPUI keyboard actions
            .on_action(cx.listener(|this, _: &RefreshTelemetry, _, cx| {
                this.store.update(cx, |s, cx| s.refresh_telemetry(cx));
            }))
            .on_action(cx.listener(|this, _: &NavigateDashboard, _, cx| {
                this.store.update(cx, |s, cx| s.navigate(Route::Dashboard, cx));
            }))
            .on_action(cx.listener(|this, _: &NavigateOptimizations, _, cx| {
                this.store
                    .update(cx, |s, cx| s.navigate(Route::Optimizations, cx));
            }))
            .on_action(cx.listener(|this, _: &NavigateDnsBench, _, cx| {
                this.store.update(cx, |s, cx| s.navigate(Route::DnsBench, cx));
            }))
            .on_action(cx.listener(|this, _: &NavigateAudit, _, cx| {
                this.store.update(cx, |s, cx| s.navigate(Route::Audit, cx));
            }))
            .on_action(cx.listener(|this, _: &NavigateSettings, _, cx| {
                this.store.update(cx, |s, cx| s.navigate(Route::Settings, cx));
            }))
            .on_action(cx.listener(|this, _: &CycleTheme, window, cx| {
                this.cycle_theme(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleDryRun, _, cx| {
                this.store.update(cx, |s, cx| s.toggle_dry_run(cx));
            }))
            .on_action(cx.listener(|this, _: &DismissModal, _, cx| {
                this.close_palette_popover(cx);
                this.store.update(cx, |s, cx| s.dismiss_modal(cx));
            }))
            .on_action(|_: &QuitApp, _, cx| cx.quit())
            // Custom frameless Windows 11 titlebar
            .child(render_titlebar(&self.store, self.palette_open, window, cx))
            // Main workspace split: Navigation rail + Active content view
            .child(
                div()
                    .flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .child(render_sidebar(&self.store, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .child(active_page),
                    ),
            )
            // Floating Catppuccin palette popover
            .when(self.palette_open, |el| {
                el.child(render_palette_popover(cx))
            })
            // Floating toast stack
            .children(render_toasts(&self.store, cx))
            // Confirmation / Report modal scrim
            .children(render_modal_overlay(
                &self.store,
                self.report_scroll.clone(),
                cx,
            ))
    }
}
