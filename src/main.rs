use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/timer.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/timer.json"))
}

fn load() -> sigmaos_timer::TimerConfig {
    let path = state_path();
    if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| sigmaos_timer::TimerConfig::from_json(&s).ok())
            .unwrap_or_else(sigmaos_timer::TimerConfig::new)
    } else {
        sigmaos_timer::TimerConfig::default()
    }
}

fn save(cfg: &sigmaos_timer::TimerConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}

/// Minimal cron-field validation: 5 fields, each non-empty.
fn valid_schedule(s: &str) -> bool {
    s.split_whitespace().count() == 5 && s.split_whitespace().all(|f| !f.is_empty())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-timer <command>\ncommands: add list remove run path");
        return Ok(());
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 {
                return Err("usage: sigmaos-timer add <id> <name> <schedule> <command...>".into());
            }
            if !valid_schedule(&args[3]) {
                return Err(
                    format!("invalid cron schedule '{}': expected 5 fields", args[3]).into(),
                );
            }
            let mut cfg = load();
            cfg.add_job(sigmaos_timer::TimerJob {
                id: args[1].clone(),
                name: args[2].clone(),
                schedule: args[3].clone(),
                command: args[4..].join(" "),
            })?;
            save(&cfg)?;
            println!("job '{}' added", args[1]);
        }
        "list" => {
            for job in load().list_jobs() {
                println!(
                    "{}: {} -> {} ({})",
                    job.id, job.name, job.command, job.schedule
                );
            }
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-timer remove <id>".into());
            }
            let mut cfg = load();
            cfg.jobs.remove(&args[1]);
            save(&cfg)?;
            println!("job '{}' removed", args[1]);
        }
        "run" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-timer run <id>".into());
            }
            let cfg = load();
            let job = cfg
                .jobs
                .get(&args[1])
                .ok_or_else(|| format!("unknown job: {}", args[1]))?;
            println!("running job '{}' ({})", job.id, job.name);
            let status = Command::new("sh").args(["-c", &job.command]).status()?;
            std::process::exit(status.code().unwrap_or(1));
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
