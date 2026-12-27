pub mod server;
pub mod thread_pool;


#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_args_success() {
        let args = vec![
            String::from("fatboy"),
            String::from("127.0.0.1"),
            String::from("7878"),
        ];

        let result = server::FatBoyServer::parse_args(&args);

        assert_eq!(result.unwrap(), "127.0.0.1:7878");
    }

    #[test]
    fn test_parse_args_missing_arguments() {
        let args = vec![
            String::from("fatboy"),
        ];

        let result = server::FatBoyServer::parse_args(&args);

        assert!(result.is_err());
    }


    //========thread pool=========

    #[test]
    fn test_thread_pool_rejects_zero_workers() {
        let result = thread_pool::ThreadPool::new(0);

        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "ThreadPool size must be greater than zero"
        );
    }

    #[test]
    fn test_thread_pool_creation() {
        let pool = thread_pool::ThreadPool::new(1);

        assert!(pool.is_ok());

        let pool = pool.unwrap();

        assert_eq!(pool.workers.len(), 1);
    }

    #[test]
    fn test_execute_job() {
        let pool = thread_pool::ThreadPool::new(2).unwrap();

        let (sender, receiver) = std::sync::mpsc::channel();

        assert!(pool.execute(move || {
            sender.send("Job executed").unwrap();
        }).is_ok());

        let result = receiver.recv_timeout(
            std::time::Duration::from_secs(2)
        );

        assert_eq!(result.unwrap(), "Job executed");
    }

    #[test]
    fn test_execute_multiple_jobs() {
        let pool = thread_pool::ThreadPool::new(2).unwrap();

        let counter = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

        for _ in 0..10 {
            let counter = std::sync::Arc::clone(&counter);

            assert!(pool.execute(move || {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }).is_ok());
        }

        // Dropping the pool waits for all queued jobs to finish.
        drop(pool);

        assert_eq!(counter.load(std::sync::atomic::Ordering::SeqCst), 10);
    }
}