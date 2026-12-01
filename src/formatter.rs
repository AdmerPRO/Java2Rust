pub(crate) fn format_rust(source: &str) -> Result<String, String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };

    let mut child = Command::new("rustfmt")
        .args([
            "--edition",
            "2024",
            "--emit",
            "stdout",
            "--config",
            "disable_all_formatting=false,skip_children=true",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!("Could not start rustfmt: {e}. Install it with: rustup component add rustfmt")
        })?;
    let written = child.stdin.take().unwrap().write_all(source.as_bytes());
    let result = child
        .wait_with_output()
        .map_err(|e| format!("Could not collect rustfmt output: {e}"))?;
    written.map_err(|e| format!("Could not send code to rustfmt: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "Rust formatting failed: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    String::from_utf8(result.stdout).map_err(|e| format!("Invalid rustfmt output: {e}"))
}
