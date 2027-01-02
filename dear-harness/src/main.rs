use std::path::PathBuf;

use clap::Parser;
use serde::Deserialize;

#[derive(Debug, Parser)]
struct Args {
    #[arg(long)]
    id: String,

    #[arg(long)]
    args_file: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Command {
    exe: String,
    args: Vec<String>,
}

fn main() {
    let args = Args::parse();
    let str = std::fs::read_to_string(&args.args_file).unwrap();
    let command = serde_json::from_str::<Command>(&str).unwrap();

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

    // 新設したワークスペースに移動
    let repository_root = {
        let mut repository_root = current_dir.clone();
        repository_root.pop();
        repository_root.push("test_repo");
        repository_root
    };
    std::env::set_current_dir(&repository_root).unwrap();

    // コマンドを実行
    let mut child = std::process::Command::new(command.exe)
        .args(command.args)
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .unwrap();
    child.wait().unwrap();
}
