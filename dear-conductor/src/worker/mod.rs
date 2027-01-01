pub trait Worker {
    fn work(&mut self);
}

pub struct EchoWorker {}

impl EchoWorker {
    pub fn new() -> Self {
        Self {}
    }
}

impl Worker for EchoWorker {
    fn work(&mut self) {}
}
