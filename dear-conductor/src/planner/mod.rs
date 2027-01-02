pub enum ExitKind {
    Exited(i32),
}

pub struct PlannerResult {
    pub exit: ExitKind,
    // stdout: String,
    // stderr: String,
}

impl PlannerResult {
    // pub fn stdout(&self) -> &str {
    //     &self.stdout
    // }

    // pub fn stderr(&self) -> &str {
    //     &self.stderr
    // }
}

pub trait Planner {
    fn run(self, spec: &str) -> PlannerResult;
}

pub struct CopilotPlanner {}

impl CopilotPlanner {
    pub fn new() -> Self {
        Self {}
    }
}

impl Planner for CopilotPlanner {
    fn run(self, _spec: &str) -> PlannerResult {
        let mut child = std::process::Command::new("copilot")
            .args(["--version"])
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .spawn()
            .unwrap();

        let exit_status = child.wait().unwrap();

        PlannerResult {
            exit: ExitKind::Exited(exit_status.code().unwrap()),
            // stdout: child.stdout.unwrap(),
        }
    }
}

pub struct EchoPlanner {}

impl EchoPlanner {
    pub fn new() -> Self {
        Self {}
    }
}

impl Planner for EchoPlanner {
    fn run(self, spec: &str) -> PlannerResult {
        print!("{}", spec);
        PlannerResult {
            exit: ExitKind::Exited(0),
        }
    }
}
