//! CLI `sigma-zfs` — dataset snapshot manager.

use clap::{Parser, Subcommand};
use sigmaos_zfs_snapshots::{Policy, Schedule, SnapStore};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "sigma-zfs", about = "SigmaOS dataset snapshot manager")]
struct Cli {
    /// State path (default: ~/.local/share/sigmaos/zfs-snapshots.json).
    #[arg(long, global = true)]
    db: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a dataset entry.
    Mkfs { name: String },
    /// Take a snapshot.
    Snap {
        dataset: String,
        name: String,
        #[arg(long)]
        note: Option<String>,
    },
    /// Destroy a snapshot.
    Unsnap { dataset: String, name: String },
    /// List snapshots (newest first).
    List { dataset: String },
    /// Set retention policy: --schedule daily --keep 7.
    Policy {
        dataset: String,
        schedule: String,
        #[arg(long)]
        keep: Option<usize>,
    },
    /// Enforce all retention policies now.
    Enforce,
    /// List datasets.
    Datasets,
}

fn db_path(cli: &Option<PathBuf>) -> PathBuf {
    cli.clone()
        .or_else(SnapStore::default_path)
        .unwrap_or_else(|| PathBuf::from("zfs-snapshots.json"))
}

fn load(cli: &Option<PathBuf>) -> Result<SnapStore, Box<dyn std::error::Error>> {
    Ok(SnapStore::load(&db_path(cli))?)
}

fn save(cli: &Option<PathBuf>, s: &SnapStore) -> Result<(), Box<dyn std::error::Error>> {
    Ok(s.save(&db_path(cli))?)
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    let cli = Cli::parse();
    match cli.command {
        Commands::Mkfs { name } => {
            let mut s = load(&cli.db)?;
            s.dataset(&name)?;
            save(&cli.db, &s)?;
            println!("dataset {} ready", name);
        }
        Commands::Snap {
            dataset,
            name,
            note,
        } => {
            let mut s = load(&cli.db)?;
            s.snap(&dataset, &name, now())?;
            if let Some(n) = note {
                if let Some(d) = s.datasets.get_mut(&dataset) {
                    if let Some(sn) = d.snapshots.get_mut(&name) {
                        sn.note = n;
                    }
                }
            }
            save(&cli.db, &s)?;
            println!("snapshot {}/{}@{}", dataset, name, now());
        }
        Commands::Unsnap { dataset, name } => {
            let mut s = load(&cli.db)?;
            s.unsnap(&dataset, &name)?;
            save(&cli.db, &s)?;
            println!("destroyed {}/{}", dataset, name);
        }
        Commands::List { dataset } => {
            for sn in load(&cli.db)?.list(&dataset) {
                println!("{:<24} {}", sn.name, sn.created_unix);
            }
        }
        Commands::Policy {
            dataset,
            schedule,
            keep,
        } => {
            let sched = match schedule.as_str() {
                "hourly" => Schedule::Hourly,
                "daily" => Schedule::Daily,
                "weekly" => Schedule::Weekly,
                "monthly" => Schedule::Monthly,
                _ => Schedule::OnDemand,
            };
            let mut s = load(&cli.db)?;
            let ds = s.dataset(&dataset)?;
            ds.policies = vec![Policy {
                schedule: sched,
                keep,
            }];
            save(&cli.db, &s)?;
            println!("policy set: {} keep={:?}", sched.as_str(), keep);
        }
        Commands::Enforce => {
            let mut s = load(&cli.db)?;
            let removed = s.enforce();
            save(&cli.db, &s)?;
            for (d, names) in removed {
                println!("{}: removed {:?}", d, names);
            }
        }
        Commands::Datasets => {
            for (name, d) in &load(&cli.db)?.datasets {
                println!("{:<20} {} snapshot(s)", name, d.snapshots.len());
            }
        }
    }
    Ok(())
}
