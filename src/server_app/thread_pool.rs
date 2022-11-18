use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use crate::server_app::biblical_error::BiblicalError;

pub struct ThreadPool {
    _workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

type Job = Box<dyn FnOnce() -> Result<(), BiblicalError> + Send>;

impl ThreadPool {
    pub fn new(size: usize) -> Result<ThreadPool, BiblicalError> {
        if size == 0 {
            return Err(BE::new(CustomError{}, "Size0 Thread Pool Attempt"));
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

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() -> Result<(), BiblicalError>  + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.send(job).unwrap();
    }
}

struct Worker {
    id: usize,
    thread: thread::JoinHandle<Result<(), BiblicalError>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || -> Result<(), BiblicalError> {
            loop {
                let job = receiver.lock().unwrap().recv().unwrap();
                // worker runs the Command
                job()?;
            };
        });

        Worker {
            id,
            thread,
        }
    }
}
