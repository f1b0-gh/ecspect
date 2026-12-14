use super::EmbeddedReference;
use crate::Error;
use serde_json::json;
use std::sync::{
    Arc, Barrier,
    atomic::{AtomicUsize, Ordering},
};

#[test]
fn repeated_reads_reuse_one_successful_evaluation() -> Result<(), Error> {
    let cache = EmbeddedReference::new();
    let count = AtomicUsize::new(0);
    let first = cache.get_or_try_init(|| {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(json!({"fields":{"pid":"long"}}))
    })?;
    let next = cache.get_or_try_init(|| {
        count.fetch_add(1, Ordering::SeqCst);
        Err(Error::Invalid("warm initializer invoked".into()))
    })?;
    assert!(std::ptr::eq(first, next));
    assert_eq!(next, &json!({"fields":{"pid":"long"}}));
    assert_eq!(count.load(Ordering::SeqCst), 1);
    Ok(())
}

#[test]
fn failures_preserve_the_original_error_and_allow_retry() -> Result<(), Error> {
    let cache = EmbeddedReference::new();
    let count = AtomicUsize::new(0);
    let error = cache.get_or_try_init(|| {
        count.fetch_add(1, Ordering::SeqCst);
        Err(Error::Nickel("original failure".into()))
    });
    assert!(matches!(error, Err(Error::Nickel(ref message)) if message == "original failure"));
    assert_eq!(
        cache.get_or_try_init(|| {
            count.fetch_add(1, Ordering::SeqCst);
            Ok(json!(42))
        })?,
        &json!(42)
    );
    assert_eq!(
        cache.get_or_try_init(|| {
            count.fetch_add(1, Ordering::SeqCst);
            Ok(json!(99))
        })?,
        &json!(42)
    );
    assert_eq!(count.load(Ordering::SeqCst), 2);
    Ok(())
}

#[test]
fn concurrent_cold_loads_publish_exactly_one_value() -> Result<(), Error> {
    let cache = Arc::new(EmbeddedReference::new());
    let start = Arc::new(Barrier::new(8));
    let count = Arc::new(AtomicUsize::new(0));
    let mut threads = Vec::new();
    for _ in 0..8 {
        let (cache, start, count) = (cache.clone(), start.clone(), count.clone());
        threads.push(std::thread::spawn(move || -> Result<usize, Error> {
            start.wait();
            let value = cache.get_or_try_init(|| {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(json!([1, 2, 3]))
            })?;
            assert_eq!(value, &json!([1, 2, 3]));
            Ok(std::ptr::from_ref(value) as usize)
        }));
    }
    let mut address = None;
    for worker in threads {
        let pointer = worker
            .join()
            .map_err(|_| Error::Invalid("cache worker panicked".into()))??;
        if let Some(previous) = address {
            assert_eq!(pointer, previous);
        }
        address = Some(pointer);
    }
    assert_eq!(count.load(Ordering::SeqCst), 1);
    Ok(())
}

#[test]
#[allow(clippy::panic)] // Intentional poison injection in this test only.
fn cache_instances_are_independent_and_poisoned_initialization_refuses() -> Result<(), Error> {
    let healthy = EmbeddedReference::new();
    let other = EmbeddedReference::new();
    assert_eq!(healthy.get_or_try_init(|| Ok(json!(1)))?, &json!(1));
    assert_eq!(other.get_or_try_init(|| Ok(json!(2)))?, &json!(2));
    let poisoned = Arc::new(EmbeddedReference::new());
    let worker_cache = poisoned.clone();
    let worker = std::thread::spawn(move || -> Result<(), Error> {
        let _guard = worker_cache
            .initializing
            .lock()
            .map_err(|_| Error::Invalid("unexpected preexisting poison".into()))?;
        panic!("intentional initializer poison");
    });
    assert!(worker.join().is_err());
    let mut invoked = false;
    let result = poisoned.get_or_try_init(|| {
        invoked = true;
        Ok(json!(3))
    });
    assert!(matches!(result, Err(Error::Invalid(ref message)) if message.contains("poison")));
    assert!(!invoked);
    assert_eq!(healthy.get_or_try_init(|| Ok(json!(99)))?, &json!(1));
    Ok(())
}
