/// install-plugin.sh uses `read -n` and `[[ =~ ]]`, which dash lacks, so it
/// must run under bash. Skipped where the script is not in the source tree.
#[test]
fn install_plugin_runs_under_bash() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/install-plugin.sh");
    let Ok(script) = std::fs::read_to_string(path) else {
        return;
    };
    let first = script.lines().next().unwrap_or("");
    assert_eq!(first, "#!/usr/bin/env bash");
}
