use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum BackendType {
    Echo,
    Copilot,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub backend_type: BackendType,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            backend_type: BackendType::Copilot,
        }
    }
}
