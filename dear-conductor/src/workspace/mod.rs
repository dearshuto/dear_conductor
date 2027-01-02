use std::path::{Path, PathBuf};

use crate::config::BackendType;
use crate::planner::{CopilotPlanner, EchoPlanner};
use crate::task::TaskStorage;
use crate::worker::{EchoWorker, Worker};
use crate::{config::Config, planner::Planner};

pub struct Workspace {
    repository_root: PathBuf,
    workspace_root: PathBuf,
    config: Config,
}

impl Workspace {
    pub fn new<T: AsRef<Path>>(path: T) -> Self {
        let repository_root = path.as_ref().to_path_buf();

        let mut workspace_root = repository_root.clone();
        workspace_root.push(".dearc");

        let config_path = {
            let mut path = workspace_root.clone();
            path.push("config.toml");
            path
        };
        let config = if config_path.exists() {
            let config_str = std::fs::read_to_string(&config_path).unwrap();
            toml::from_str::<Config>(&config_str).unwrap()
        } else {
            Config::default()
        };

        Self {
            repository_root,
            workspace_root,
            config,
        }
    }

    pub fn init(&self) {
        if !std::fs::exists(&self.repository_root).unwrap() {
            return;
        }

        // 作業ディレクトリーを作成
        {
            if std::fs::exists(&self.workspace_root).unwrap() {
                // 多重初期化
                return;
            }

            std::fs::create_dir(&self.workspace_root).unwrap();
        }

        // 設定ファイルを作成
        {
            let mut path = self.repository_root.clone();
            path.push(".dearc");
            path.push("config.toml");

            let str = toml::to_string(&Config::default()).unwrap();
            std::fs::write(&path, &str).unwrap();
        }

        // スキルファイルを作成
        {
            let mut path = self.repository_root.clone();
            path.push(".dearc");
            path.push("skills");
            std::fs::create_dir(&path).unwrap();

            path.push("hello-world");
            std::fs::create_dir(&path).unwrap();
            path.push("SKILL.md");
            std::fs::write(&path, "").unwrap();

            path.pop();
            path.pop();

            path.push("hello-skill");
            std::fs::create_dir(&path).unwrap();
            path.push("SKILL.md");
            std::fs::write(&path, "").unwrap();
        }
    }

    pub fn create_ticket(&self) -> uuid::Uuid {
        let id = uuid::Uuid::now_v7();

        let ticket_dir = {
            let mut ticket_dir = self.workspace_root.clone();
            ticket_dir.push(id.to_string());
            ticket_dir
        };

        std::fs::create_dir(&ticket_dir).unwrap();

        // スペックファイル
        let spec_file = {
            let mut spec_file_path = ticket_dir.clone();
            spec_file_path.push("spec.md");
            spec_file_path
        };
        std::fs::write(&spec_file, "").unwrap();

        id
    }

    pub fn plan(&self, id: &uuid::Uuid) {
        match self.config.backend_type {
            BackendType::Echo => self.plan_impl(id, EchoPlanner::new()),
            BackendType::Copilot => self.plan_impl(id, CopilotPlanner::new()),
        }
    }

    fn plan_impl<T: Planner>(&self, id: &uuid::Uuid, planner: T) {
        let spec_path = {
            let mut buffer = self.workspace_root.clone();
            buffer.push(id.to_string());
            buffer.push("spec.md");
            buffer
        };

        let spec = std::fs::read_to_string(spec_path).unwrap();
        let _result = planner.run(&spec);

        let task_path = {
            let mut path = self.workspace_root.clone();
            path.push(id.to_string());
            path.push("task.json");
            path
        };
        let str = serde_json::to_string(&TaskStorage::default()).unwrap();
        std::fs::write(&task_path, &str).unwrap();
    }

    pub fn work(&self, id: &uuid::Uuid, index: usize) {
        match self.config.backend_type {
            BackendType::Echo => self.work_impl(id, index, EchoWorker::new()),
            BackendType::Copilot => {}
        }
    }

    fn work_impl<T: Worker>(&self, id: &uuid::Uuid, index: usize, mut worker: T) {
        let task_path = {
            let mut path = self.workspace_root.clone();
            path.push(id.to_string());
            path.push("task.json");
            path
        };
        if !task_path.exists() {
            return;
        }

        let str = std::fs::read_to_string(&task_path).unwrap();
        let task_storage = serde_json::from_str::<TaskStorage>(&str).unwrap();
        let Some(task) = task_storage.tasks().get(index) else {
            println!("no task");
            return;
        };

        println!("{}", task_storage.summary());
        worker.work(&task);
    }
}
