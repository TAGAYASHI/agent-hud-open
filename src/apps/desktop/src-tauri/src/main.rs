fn main() {
    // The MacBook Air installer always lands in /Applications. Keep this path
    // outside target/ so client hook and MCP entries are stable across rebuilds;
    // AGENT_HUD_CANONICAL_EXECUTABLE supports a relocated local installation.
    let canonical_executable = std::env::var_os("AGENT_HUD_CANONICAL_EXECUTABLE")
        .map(std::path::PathBuf::from)
        .or_else(|| Some("/Applications/Agent HUD.app/Contents/MacOS/Agent HUD".into()));

    agent_hud_host::run_with_options(
        tauri::generate_context!(),
        None,
        agent_hud_host::HostOptions {
            canonical_executable,
        },
    );
}
