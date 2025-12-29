use miette::{IntoDiagnostic, Result};
use std::process::ExitCode;

#[tokio::main]
async fn main() -> Result<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: mcp-shim <command> [args...]");
        return Ok(ExitCode::from(1));
    }

    let code = mcp_shim::run(&args[0], &args[1..])
        .await
        .into_diagnostic()?;
    Ok(ExitCode::from(code as u8))
}
