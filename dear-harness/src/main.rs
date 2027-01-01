use std::str::FromStr;

use clap::Parser;

#[derive(Debug, Parser)]
struct Args {
    #[arg(long)]
    id: String,

    #[arg(long)]
    index: usize,
}

fn main() {
    let args = Args::parse();

    let current_dir = std::env::current_dir().unwrap();

    let mut child = std::process::Command::new("git")
        .args([
            "worktree",
            "add",
            "-b",
            "feature/test",
            "../test_repo",
            "develop",
        ])
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .unwrap();
    child.wait().unwrap();

    let repository_root = {
        let mut repository_root = current_dir.clone();
        repository_root.pop();
        repository_root.push("test_repo");
        repository_root
    };
    let workspace = dear_conductor::Workspace::new(&repository_root);
    let id = uuid::Uuid::from_str(&args.id).unwrap();
    workspace.work(&id, args.index, dear_conductor::EchoWorker::new());
}
