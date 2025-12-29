use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: mcp-shim <command> [args...]");
        return ExitCode::from(1);
    }

    match mcp_shim::run(&args[0], &args[1..]).await {
        Ok(code) => ExitCode::from(code as u8),
        Err(e) => {
            eprintln!("mcp-shim: {e}");
            ExitCode::from(1)
        }
    }
}
