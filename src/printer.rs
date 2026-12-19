mod queue;

use queue::Queue;

pub struct Printer {
    tasks: Queue<String>,
}

impl Printer {
    pub fn new() -> Self {
        Self {
            tasks: Queue::new(),
        }
    }

    pub fn add(&mut self, task: String) {
        self.tasks.enqueue(task)
    }

    pub fn run(&mut self) {
        while let Some(task) = self.tasks.dequeue() {
            println!("{task} completed");
        }
    }
}

impl Default for Printer {
    fn default() -> Self {
        Self::new()
    }
}
