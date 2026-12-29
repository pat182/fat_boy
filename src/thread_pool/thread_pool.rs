use std::sync::{Arc, Mutex, mpsc};
use crate::thread_pool::{
    Job,
    Worker
};

#[derive(Debug)]
pub struct ThreadPool {
    pub(crate) workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool{
	pub fn new(size: usize) -> Result<ThreadPool, String> {
        if size == 0 { return Err(String::from("ThreadPool size must be greater than zero")); }

        let (sender, receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            // create workers
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        Ok(ThreadPool {

            workers,
            sender: Some(sender),

        })
    }
    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }
	pub fn execute<F>(&self, f: F) -> Result<(), std::sync::mpsc::SendError<Job>>
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender
        .as_ref()
        .expect("ThreadPool sender is not initialized")
        .send(job)
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in self.workers.drain(..) {
            println!("Shutting down worker {}", worker.id);

            worker.thread.join().unwrap();
        }
    }
}



