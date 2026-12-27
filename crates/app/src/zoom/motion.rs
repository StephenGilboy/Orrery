//! Whether someone asked their computer for less motion (D-150).

/// Whether macOS says to reduce motion. Elsewhere nobody is asked, and it is no.
pub fn wants_less_motion() -> bool {
    #[cfg(target_os = "macos")]
    {
        let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
        workspace.accessibilityDisplayShouldReduceMotion()
    }
    #[cfg(not(target_os = "macos"))]
    false
}
