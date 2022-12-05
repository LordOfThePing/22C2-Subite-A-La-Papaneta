//! Threadpool modeled to run commands
use crate::server_app::biblical_error::{BiblicalError, BiblicalError as BE, CustomError};
use std::any::Any;
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Msg>,
}

enum Msg {
    Job(Job),
    Halt,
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
            workers: workers,
            sender,
        })
    }

    /// Executes a closure and returns the appropiate BiblicalError in case of failure
    pub fn execute<F>(&mut self, f: F) -> Result<(), BiblicalError>
    where
        F: FnOnce() -> Result<(), BiblicalError> + Send + 'static,
    {
        let mut id: isize = -1;
        for i in 0..self.workers.len() {
            if self.workers.get(i).unwrap().thread.is_finished() {
                id = i as isize;
                break;
            }
        }
        if id != -1 {
            return Err(BE::new(CustomError{}, "Threadpool shutdown."));
        }

        let job = Box::new(f);
        self.sender
            .send(Msg::Job(job))
            .map_err(|err| -> BE { BE::new(err, "Channel send error") })?;
        Ok(())
    }

    /// Graceful shutdown of the ThreadPool
    pub fn shutdown(self){
        println!("Shutting down ThreadPool");
        for _i in 0..self.workers.len() {
            if self.sender.send(Msg::Halt).is_err(){};
        }
        for worker in self.workers{
            worker.thread.join();
        }
    }
}

struct Worker {
    _id: usize,
    thread: thread::JoinHandle<Result<(), BiblicalError>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Msg>>>) -> Worker {
        let thread = thread::spawn(move || -> Result<(), BiblicalError> {
            loop {
                match receiver.lock() {
                    Ok(receiver) => {
                        match receiver.recv().map_err(|err| -> BE { BE::new(err, "Channel Receiver Error") })? {
                            Msg::Job(job) => {
                                // worker runs the Command
                                if let Err(e) = job() {
                                    println!("Threadpool encountered an error while executing a command\n{}", e);
                                    return Err(e);
                                }
                            },
                            Msg::Halt => return Ok(())
                        }
                    },
                    Err(err) => return Err(BE::new(err, "Channel Receiver Error")),
                };

            }
        });

        Worker {
            _id: id,
            thread: thread,
        }
    }
}
