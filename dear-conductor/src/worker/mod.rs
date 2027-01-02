use crate::task::Task;

pub trait Worker {
    fn work(&mut self, task: &Task);
}

pub struct EchoWorker {}

impl EchoWorker {
    pub fn new() -> Self {
        Self {}
    }
}

impl Worker for EchoWorker {
    fn work(&mut self, task: &Task) {
        println!("title: {}", task.title());
        println!("goal: {}", task.goal());
        println!("write scopes: {:?}", task.write_scopes());
        println!("read_scopes: {:?}", task.read_scopes());
    }
}
