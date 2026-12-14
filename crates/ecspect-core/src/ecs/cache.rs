//! One successfully evaluated immutable embedded reference, private to ecs.
use crate::Error;
use serde_json::Value;
use std::sync::{Mutex, OnceLock};

pub(super) struct EmbeddedReference {
    value: OnceLock<Value>,
    initializing: Mutex<()>,
}
impl EmbeddedReference {
    pub(super) const fn new() -> Self {
        Self {
            value: OnceLock::new(),
            initializing: Mutex::new(()),
        }
    }
    pub(super) fn get_or_try_init(
        &self,
        initialize: impl FnOnce() -> Result<Value, Error>,
    ) -> Result<&Value, Error> {
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        let _guard = self.initializing.lock().map_err(|_| {
            Error::Invalid("embedded reference initialization mutex is poisoned".into())
        })?;
        // Another thread may have completed initialization while this one waited.
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        // Evaluation errors are returned unchanged and never stored. A later
        // call can retry; only a complete successful value becomes shared.
        self.value.set(initialize()?).map_err(|_| {
            Error::Invalid("embedded reference initialized outside its exclusive guard".into())
        })?;
        self.value.get().ok_or_else(|| {
            Error::Invalid("embedded reference initialization produced no value".into())
        })
    }
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
