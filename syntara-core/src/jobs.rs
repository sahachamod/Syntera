use crate::error::SyntaraError;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Notify};

#[async_trait::async_trait]
pub trait Job: Send + Sync + 'static {
    fn name(&self) -> &str;
    fn queue(&self) -> &str {
        "default"
    }
    fn max_retries(&self) -> u32 {
        3
    }
    fn retry_delay(&self) -> Duration {
        Duration::from_secs(5)
    }
    async fn handle(&self) -> Result<(), SyntaraError>;
    async fn failed(&self, _error: &SyntaraError) {}
}

struct QueuedJob {
    job: Arc<dyn Job>,
    attempts: u32,
}

pub struct JobQueue {
    queues: Arc<Mutex<std::collections::HashMap<String, VecDeque<QueuedJob>>>>,
    notify: Arc<Notify>,
    running: Arc<std::sync::atomic::AtomicBool>,
}

impl JobQueue {
    pub fn new() -> Self {
        Self {
            queues: Arc::new(Mutex::new(std::collections::HashMap::new())),
            notify: Arc::new(Notify::new()),
            running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    pub async fn dispatch(&self, job: Arc<dyn Job>) {
        let queue_name = job.queue().to_string();
        let mut queues = self.queues.lock().await;
        queues
            .entry(queue_name)
            .or_default()
            .push_back(QueuedJob { job, attempts: 0 });
        self.notify.notify_one();
    }

    pub async fn dispatch_delayed(&self, job: Arc<dyn Job>, delay: Duration) {
        let this = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            this.dispatch(job).await;
        });
    }

    pub fn start_worker(&self, concurrency: usize) {
        self.running
            .store(true, std::sync::atomic::Ordering::SeqCst);

        for _ in 0..concurrency {
            let queues = self.queues.clone();
            let notify = self.notify.clone();
            let running = self.running.clone();

            tokio::spawn(async move {
                loop {
                    if !running.load(std::sync::atomic::Ordering::SeqCst) {
                        break;
                    }

                    let job = {
                        let mut qs = queues.lock().await;
                        let mut found = None;
                        for queue in qs.values_mut() {
                            if let Some(queued) = queue.pop_front() {
                                found = Some(queued);
                                break;
                            }
                        }
                        found
                    };

                    match job {
                        Some(mut queued) => {
                            queued.attempts += 1;
                            let job_name = queued.job.name().to_string();
                            tracing::info!(job = %job_name, attempt = queued.attempts, "Processing job");

                            match queued.job.handle().await {
                                Ok(()) => {
                                    tracing::info!(job = %job_name, "Job completed");
                                }
                                Err(e) => {
                                    tracing::error!(job = %job_name, error = %e, "Job failed");
                                    if queued.attempts < queued.job.max_retries() {
                                        let delay = queued.job.retry_delay();
                                        tracing::info!(
                                            job = %job_name,
                                            retry_in_secs = delay.as_secs(),
                                            "Scheduling retry"
                                        );
                                        let queues = queues.clone();
                                        let queue_name = queued.job.queue().to_string();
                                        tokio::spawn(async move {
                                            tokio::time::sleep(delay).await;
                                            let mut qs = queues.lock().await;
                                            qs.entry(queue_name)
                                                .or_default()
                                                .push_back(queued);
                                        });
                                    } else {
                                        queued.job.failed(&e).await;
                                        tracing::error!(
                                            job = %job_name,
                                            "Job exhausted all retries"
                                        );
                                    }
                                }
                            }
                        }
                        None => {
                            notify.notified().await;
                        }
                    }
                }
            });
        }
    }

    pub fn stop(&self) {
        self.running
            .store(false, std::sync::atomic::Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    pub async fn pending_count(&self) -> usize {
        let queues = self.queues.lock().await;
        queues.values().map(|q| q.len()).sum()
    }
}

impl Default for JobQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for JobQueue {
    fn clone(&self) -> Self {
        Self {
            queues: self.queues.clone(),
            notify: self.notify.clone(),
            running: self.running.clone(),
        }
    }
}
