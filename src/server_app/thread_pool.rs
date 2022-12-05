//! Threadpool modeled to run commands
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE, CustomError};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub struct ThreadPool {
    _workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

type Job = Box<dyn FnOnce() -> Result<(), BiblicalError> + Send>;

impl ThreadPool {
    /// Creates a threadpool with the ammount of threads indicated by size
    pub fn new(size: usize) -> Result<ThreadPool, BiblicalError> {
        if size == 0 {
            return Err(BE::new(CustomError {}, "Size0 Thread Pool Attempt"));
        }

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        Ok(ThreadPool {
            _workers: workers,
            sender,
        })
    }

    /// Executes a closure and returns the appropiate BiblicalError in case of failure
    pub fn execute<F>(&self, f: F) -> Result<(), BiblicalError>
    where
        F: FnOnce() -> Result<(), BiblicalError> + Send + 'static,
    {
        let job = Box::new(f);
        self.sender
            .send(job)
            .map_err(|err| -> BE { BE::new(err, "Channel send error") })?;
        Ok(())
    }
}

struct Worker {
    _id: usize,
    _thread: thread::JoinHandle<Result<(), BiblicalError>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || -> Result<(), BiblicalError> {
            loop {
                let job = match receiver.lock() {
                    Ok(receiver) => receiver
                        .recv()
                        .map_err(|err| -> BE { BE::new(err, "Channel Receiver Error") })?,
                    Err(err) => return Err(BE::new(err, "Channel Receiver Error")),
                };
                // worker runs the Command
                job()?;
            }
        });

        Worker {
            _id: id,
            _thread: thread,
        }
    }
}
