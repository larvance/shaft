//! Shaft - Universal Offline File Converter & Archive Utility Desktop Shell.
#![forbid(unsafe_code)]

use strata::platform::WindowDecoration;
use strata::prelude::{launch_with_config, View, WindowConfig};
use strata_macro::rsx;

/// Renders the native Strata RSX desktop shell view for Shaft.
pub fn render_shaft_shell() -> View {
    rsx! {
        <div class="w-full h-full flex flex-col bg-[#0b0d12] text-[#e6edf3]">
            <header class="w-full h-10 px-4 flex items-center justify-between border-b border-[#1f242c] bg-[#0f131a]">
                <span class="text-sm font-semibold tracking-tight">
                    {"Shaft - Offline Universal Media & Archive Transcoder"}
                </span>
                <span class="text-xs text-[#8b949e]">
                    {"Offline"}
                </span>
            </header>
            <main class="flex-1 flex flex-col items-center justify-center p-8 gap-3">
                <span class="text-lg font-semibold tracking-tight">
                    {"Shaft - Universal File Converter & Archive Utility"}
                </span>
                <span class="text-xs text-[#8b949e]">
                    {"Images - Audio - Video - Documents - Hardened Archive Extraction"}
                </span>
            </main>
            <footer class="w-full h-7 px-4 flex items-center justify-between border-t border-[#1f242c] bg-[#0f131a] text-xs text-[#8b949e]">
                <span>{"Security: Offline Archive Sanitizer"}</span>
                <span>{"Engine: Strata RSX - Pure Safe Rust"}</span>
            </footer>
        </div>
    }
}

/// Launches the native Strata desktop window for Shaft.
pub fn run_desktop_window() {
    let config = WindowConfig {
        title: "Shaft - Universal Offline File Converter & Archive Utility".to_string(),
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
    fn shaft_shell_renders() {
        let _view = render_shaft_shell();
    }
}
