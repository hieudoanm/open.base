//! OpenBase — a single-binary Back-end as a Service.
//!
//! `open-base` starts the HTTP server; `open-base mcp serve` starts the MCP
//! server on stdio; `open-base db …` converts DBML files. The servers share the
//! same SQLite database.

mod figlet;

mod db;

use std::io::Write;

/// USAGE lists the accepted command lines. The default is the HTTP server, so
/// `open-base` and `open-base serve` both start it.
const USAGE: &str = "\
OpenBase - Back-end as a Service

Usage:
  open-base              Start the HTTP server
  open-base serve        Start the HTTP server
  open-base kv           Start the KV (Redis-style) TCP server
  open-base kv --port N  KV server on port N (default 6379)
  open-base db sql|mermaid|svg|all|parse [file.dbml] [-o out]
                       Convert DBML to SQL, Mermaid, SVG or a JSON summary
                       ('-' reads the schema from stdin)
  open-base mcp serve    Start the MCP server on stdio
  open-base mcp serve --kv HOST:PORT
                       MCP server proxying a remote open-base kv server
  open-base --help       Show this message
  open-base --version    Show the version";

/// Reports whether the arguments select the stdio MCP server, with the
/// optional `--kv HOST:PORT` remote-store flag.
/// Parsed `open-base mcp serve` flags.
struct McpFlags {
    kv: Option<String>,
    http: Option<String>,
    token: Option<String>,
}

/// Reports whether the arguments select the MCP server and parses its flags.
fn mcp_args(args: &[String]) -> Option<McpFlags> {
    if args.first().map(String::as_str) != Some("mcp")
        || args.get(1).map(String::as_str) != Some("serve")
    {
        return None;
    }
    let mut flags = McpFlags {
        kv: None,
        http: None,
        token: None,
    };
    let mut i = 2;
    while i < args.len() {
        let take = |i: &mut usize| -> Option<String> {
            let value = args.get(*i + 1)?.clone();
            *i += 2;
            Some(value)
        };
        match args[i].as_str() {
            "--kv" => flags.kv = Some(take(&mut i)?),
            "--http" => flags.http = Some(take(&mut i)?),
            "--token" => flags.token = Some(take(&mut i)?),
            _ => return None,
        }
    }
    Some(flags)
}

/// Parses `open-base kv [--port N] [--bind ADDR]` into (bind, port).
fn kv_args(args: &[String]) -> Option<(String, u16)> {
    if args.first().map(String::as_str) != Some("kv") {
        return None;
    }
    let mut bind = "127.0.0.1".to_string();
    let mut port = 6379u16;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                port = args.get(i + 1)?.parse().ok()?;
                i += 2;
            }
            "--bind" => {
                bind = args.get(i + 1)?.clone();
                i += 2;
            }
            _ => return None,
        }
    }
    Some((bind, port))
}

#[tokio::main]
async fn main() {
    eprintln!("{}", figlet::self_banner());
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{USAGE}");
        return;
    }
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!(
            "open-base {} (build {})",
            env!("CARGO_PKG_VERSION"),
            env!("OPEN_BASE_BUILD_TIME")
        );
        return;
    }
    if let Some(flags) = mcp_args(&args) {
        // The MCP server is synchronous and reads stdin to EOF, so it runs on
        // this thread. It opens the same SQLite database as the HTTP server,
        // or proxies a remote `open-base kv` listener when --kv is given.
        let mut stderr = std::io::stderr();
        let result = match flags.http {
            Some(addr) => open_base_mcp::run_http(
                &addr,
                flags.token.or_else(|| std::env::var("MCP_AUTH_TOKEN").ok()),
                flags.kv,
            ),
            None => match flags.kv {
                Some(addr) => open_base_mcp::run_remote(&addr, &mut stderr),
                None => open_base_mcp::run(&mut stderr),
            },
        };
        if let Err(err) = result {
            let _ = writeln!(stderr, "open-base mcp serve: {err}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(result) = db::db_args(&args) {
        match result {
            Ok(cmd) => {
                if let Err(err) = db::run(&cmd) {
                    eprintln!("open-base db {}: {err}", cmd.command);
                    std::process::exit(1);
                }
            }
            Err(err) => {
                eprintln!("open-base db: {err}");
                std::process::exit(2);
            }
        }
        return;
    }
    if let Some((bind, port)) = kv_args(&args) {
        if let Err(err) = open_base_kv::kvproto::serve_kv(&bind, port).await {
            eprintln!("open-base kv: {err}");
            std::process::exit(1);
        }
        return;
    }
    // Bare `serve` and no arguments both start the HTTP server; anything else
    // is a typo worth reporting rather than silently ignoring.
    let starts_http = args.is_empty() || (args.len() == 1 && args[0] == "serve");
    if !starts_http {
        eprintln!("{USAGE}");
        std::process::exit(2);
    }

    open_base_server::app::serve_http().await
}
