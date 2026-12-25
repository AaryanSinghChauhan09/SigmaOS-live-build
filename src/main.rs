#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS live ISO & squashfs build orchestrator CLI (`sigmaos-live-build`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_live_build_lib::{init_or_plan_tree, validate_tree, LiveBuildConfig, LiveBuildError};

fn print_usage() {
    println!(
        "sigmaos-live-build — SigmaOS live ISO & squashfs build orchestrator\n\
         \n\
         USAGE:\n\
         \tsigmaos-live-build [--json] [--dry-run|--apply] <COMMAND> [OPTIONS]\n\
         \n\
         COMMANDS:\n\
         \tplan --dir <path> [--suite <trixie>] [--arch <amd64|arm64|riscv64>] [--epoch <u64>]\n\
         \tvalidate --dir <path>\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, LiveBuildError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "plan" => {
            let dir = flag_value(rest, "--dir")
                .ok_or_else(|| LiveBuildError::Validation("missing --dir".into()))?;
            let suite = flag_value(rest, "--suite").unwrap_or_else(|| "trixie".into());
            let arch = flag_value(rest, "--arch").unwrap_or_else(|| "amd64".into());
            let epoch = flag_value(rest, "--epoch")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(1_735_000_000);

            let cfg = LiveBuildConfig {
                suite,
                architecture: arch,
                source_date_epoch: epoch,
                keyring_path: "/usr/share/keyrings/debian-archive-keyring.gpg".into(),
                archive_areas: vec!["main".into(), "non-free-firmware".into()],
                packages: vec![
                    "pipewire".into(),
                    "wireplumber".into(),
                    "timeshift".into(),
                    "shim-signed".into(),
                ],
            };
            let plan = init_or_plan_tree(&PathBuf::from(dir), &cfg, dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"suite\":\"{}\",\"arch\":\"{}\",\"epoch\":{},\"dry_run\":{},\"stages\":{}}}",
                    json_escape(&plan.suite),
                    json_escape(&plan.architecture),
                    plan.source_date_epoch,
                    plan.dry_run,
                    plan.stages.len()
                ))
            } else {
                Ok(format!(
                    "live-build plan ({}, {}, epoch={}, dry_run={}):\n{}",
                    plan.suite,
                    plan.architecture,
                    plan.source_date_epoch,
                    plan.dry_run,
                    plan.stages.join("\n")
                ))
            }
        }
        "validate" => {
            let dir = flag_value(rest, "--dir")
                .ok_or_else(|| LiveBuildError::Validation("missing --dir".into()))?;
            validate_tree(&PathBuf::from(dir))?;
            if json_mode {
                Ok("{\"status\":\"ok\",\"valid\":true}".into())
            } else {
                Ok("live-build tree is compliant".into())
            }
        }
        other => Err(LiveBuildError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
