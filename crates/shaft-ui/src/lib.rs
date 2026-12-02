//! Shaft — Pure Strata v2 RSX & Aerovex Design Universal Converter Shell (`PublicFree`, Zero-DRM).
//!
//! Legacy Tauri/React TSX frontend code has been archived in `archive/legacy-tauri-tsx/`.
//! Per Principle 1 (`PublicFree`), Shaft links **ZERO** commercial AVPK DRM crates
//! (`avpk_core`, `avpk_runtime`, `avpk_product`) and operates completely offline.
#![forbid(unsafe_code)]

use aerovex_design::prelude::{StatusBar, StatusBarItem, TierBadge, TitleBar, View};
use avpk_entitlements::PublicEntitlementStore;
use strata::platform::WindowDecoration;
use strata::prelude::{launch_with_config, WindowConfig};
use strata_macro::rsx;

/// Renders the canonical Strata v2 + `aerovex_design` Shaft desktop shell view.
pub fn render_shaft_shell() -> View {
    let summary = PublicEntitlementStore::ui_summary();
    let badge = TierBadge(summary.tier, None, Some(true), None);
    let titlebar = TitleBar(
        Vec::new(),
        None,
        Some("Shaft — Offline Universal Media & Archive Transcoder".to_string()),
        None,
        Some("PublicFree".to_string()),
        Some(vec![badge]),
        None,
        None,
        None,
        None,
        None,
    );
    let left_status = StatusBarItem(
        "Security".to_string(),
        Some("PublicFree · Zero-DRM · Offline Archive Sanitizer".to_string()),
        None,
        None,
        None,
        None,
    );
    let right_status = StatusBarItem(
        "Engine".to_string(),
        Some("Strata v2 RSX · Pure Safe Rust".to_string()),
        None,
        None,
        None,
        None,
    );
    let statusbar = StatusBar(
        Some(left_status),
        Some(right_status),
        None,
        None,
        Vec::new(),
    );

    rsx! {
        <div class="w-full h-full flex flex-col bg-[#0b0d12] text-[#e6edf3]">
            {titlebar}
            <div class="flex-1 flex flex-col items-center justify-center p-8 gap-3">
                <span class="text-lg font-semibold tracking-tight">
                    {"Shaft — Strata v2 Universal Transcoder Initialized"}
                </span>
                <span class="text-xs text-[#8b949e]">
                    {"Images · Audio · Video · Documents · Hardened Archive Extraction (Zero-DRM)"}
                </span>
            </div>
            {statusbar}
        </div>
    }
}

/// Launches the native Strata v2 desktop window for Shaft (zero DRM / zero network startup).
pub fn run_desktop_window() {
    let config = WindowConfig {
        title: "Shaft — Offline Universal Media & Archive Transcoder".to_string(),
        width: 1280,
        height: 820,
        decoration: WindowDecoration::FramelessTransparent,
        ..Default::default()
    };
    let _ = launch_with_config(render_shaft_shell, config);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaft_public_free_shell_renders_without_drm() {
        let toml = include_str!("../../../aerovex.product.toml");
        assert!(toml.contains("class = \"public_free\""));
        assert!(toml.contains("version = 0"));
        let _view = render_shaft_shell();
    }
}
