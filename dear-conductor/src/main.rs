mod config;
mod planner;
mod task;
mod worker;
mod workspace;

use std::{io::Write, str::FromStr};

use clap::Parser;

use crate::{planner::EchoPlanner, worker::EchoWorker, workspace::Workspace};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    subcommand: Subcommand,
}

#[derive(clap::Subcommand, Debug)]
enum Subcommand {
    Init,
    CreateTicket,
    Plan(PlanArgs),
    Work(WorkArgs),
}

#[derive(clap::Args, Debug)]
struct PlanArgs {
    #[arg(long)]
    id: String,
}

#[derive(clap::Args, Debug)]
struct WorkArgs {
    #[arg(long)]
    id: String,

    #[arg(long)]
    index: usize,
}

fn main() {
    let args = Args::parse();

    let current_dir = std::env::current_dir().unwrap();
    let workspace = Workspace::new(&current_dir);

    match args.subcommand {
        Subcommand::Init => workspace.init(),
        Subcommand::CreateTicket => {
            let id = workspace.create_ticket();
            std::io::stdout()
                .lock()
                .write(&id.to_string().as_bytes())
                .unwrap();
        }
        Subcommand::Plan(args) => {
            let id = uuid::Uuid::from_str(&args.id).unwrap();
            workspace.plan(&id, EchoPlanner::new());
        }
        Subcommand::Work(args) => {
            let id = uuid::Uuid::from_str(&args.id).unwrap();
            workspace.work(&id, args.index, EchoWorker::new());
        }
    }
}
