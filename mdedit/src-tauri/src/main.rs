// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut mcp_workspace: Option<String> = None;
    let mut mcp_readonly = false;
    let mut saw_mcp_flag = false;

    let mut i = 1usize;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--mcp-readonly" {
            mcp_readonly = true;
        } else if arg == "--mcp" {
            saw_mcp_flag = true;
            if let Some(next) = args.get(i + 1) {
                if !next.starts_with('-') {
                    mcp_workspace = Some(next.clone());
                    i += 1;
                }
            }
        } else if let Some(val) = arg.strip_prefix("--mcp=") {
            saw_mcp_flag = true;
            if !val.trim().is_empty() {
                mcp_workspace = Some(val.to_string());
            }
        }
        i += 1;
    }

    if saw_mcp_flag {
        let workspace = match mcp_workspace {
            Some(w) if !w.trim().is_empty() => w,
            _ => {
                eprintln!("Usage: tildex --mcp <workspace_path> [--mcp-readonly]");
                std::process::exit(2);
            }
        };
        if let Err(err) = tildex_lib::mcp::run_stdio_server(&workspace, mcp_readonly) {
            eprintln!("Tildex MCP server error: {err}");
            std::process::exit(1);
        }
        return;
    }

    tildex_lib::run()
}
