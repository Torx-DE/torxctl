//! torxctl: command line client for the Torx control socket. Run it
//! without arguments for the full command list (mode, windows, focus,
//! close, minimize, launch, space, settings, reload, config, quit).

use std::process::ExitCode;

use torx_ipc::{Client, Request, Response};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = match parse_args(&args) {
        Ok(r) => r,
        Err(()) => {
            print_usage();
            return ExitCode::from(2);
        }
    };
    let Some(request) = parsed else {
        print_usage(); // help-only invocation
        return ExitCode::SUCCESS;
    };

    let mut client = match Client::connect_default() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("torxctl: cannot reach the compositor: {err}");
            eprintln!("(is torx running? TORX_SOCK/XDG_RUNTIME_DIR override the socket path)");
            return ExitCode::FAILURE;
        }
    };

    match client.request(request) {
        Ok(resp) => {
            print_response(&resp);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("torxctl: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Parse argv into a request. `None` on usage error; `Some(None)` for help.
fn parse_args(args: &[String]) -> Result<Option<Request>, ()> {
    let parse_u64 = |s: &str| -> Result<u64, ()> {
        s.parse::<u64>().map_err(|_| {
            eprintln!("torxctl: {s} is not a window id");
            ()
        })
    };
    match args.first().map(String::as_str) {
        None | Some("-h") | Some("--help") | Some("help") => Ok(None),
        Some("mode") => match args.get(1).map(String::as_str) {
            None => Ok(Some(Request::ModeGet)),
            Some(m) => Ok(Some(Request::ModeSet(m.to_string()))),
        },
        Some("windows") | Some("list-windows") => Ok(Some(Request::ListWindows)),
        Some("focus") => args.get(1).map(|s| parse_u64(s).map(Request::FocusWindow)).transpose(),
        Some("close") => args.get(1).map(|s| parse_u64(s).map(Request::CloseWindow)).transpose(),
        Some("minimize") => args.get(1).map(|s| parse_u64(s).map(Request::MinimizeWindow)).transpose(),
        Some("launch") => match args.get(1) {
            Some(app) => Ok(Some(Request::Launch(app.clone()))),
            None => {
                eprintln!("torxctl: launch needs an app id or command");
                Err(())
            }
        },
        Some("space") => match args.get(1).and_then(|s| s.parse::<u32>().ok()) {
            Some(n) => Ok(Some(Request::SwitchSpace(n))),
            None => {
                eprintln!("torxctl: space needs a number");
                Err(())
            }
        },
        Some("settings") => Ok(Some(Request::ShowSettings)),
        Some("reload") => Ok(Some(Request::ConfigReload)),
        Some("config") | Some("config-dump") => Ok(Some(Request::ConfigDump)),
        Some("quit") => Ok(Some(Request::Quit)),
        Some(other) => {
            eprintln!("torxctl: unknown command {other:?}");
            Err(())
        }
    }
}

fn print_response(resp: &Response) {
    match resp {
        Response::Ok => println!("ok"),
        Response::Pong => println!("pong"),
        Response::Mode(m) => println!("{m}"),
        Response::Windows(wins) => {
            if wins.is_empty() {
                println!("no windows");
                return;
            }
            println!("{:<6} {:<14} {:<10} {:<24} rect", "id", "app", "space", "title");
            for w in wins {
                println!(
                    "{:<6} {:<14} {:<10} {:<24} {}x{} @ {},{}{}",
                    w.id,
                    w.app_id,
                    w.workspace,
                    truncate(&w.title, 24),
                    w.rect.w,
                    w.rect.h,
                    w.rect.x,
                    w.rect.y,
                    if w.focused { "  *" } else { "" }
                );
            }
        }
        Response::Config(text) => println!("{text}"),
        Response::Error(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max - 1).collect();
        format!("{cut}…")
    }
}

fn print_usage() {
    println!("torxctl: control the Torx compositor");
    println!();
    println!("  mode [tiling|classic|dock|strip]  get or set the workflow mode");
    println!("  windows                           list windows");
    println!("  focus <id>                        focus a window");
    println!("  close <id>                        close a window");
    println!("  minimize <id>                     minimize a window");
    println!("  launch <app-id|command>           launch an app");
    println!("  space <1..N>                      switch space");
    println!("  reload                            reload the config from disk");
    println!("  config                            dump the effective config");
    println!("  quit                              end the session");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_commands() {
        assert_eq!(parse_args(&strs(&["mode"])).unwrap(), Some(Request::ModeGet));
        assert_eq!(
            parse_args(&strs(&["mode", "dock"])).unwrap(),
            Some(Request::ModeSet("dock".into()))
        );
        assert_eq!(parse_args(&strs(&["windows"])).unwrap(), Some(Request::ListWindows));
        assert_eq!(
            parse_args(&strs(&["focus", "12"])).unwrap(),
            Some(Request::FocusWindow(12))
        );
        assert!(parse_args(&strs(&["focus", "abc"])).is_err());
        assert!(parse_args(&strs(&["wat"])).is_err());
    }
}
