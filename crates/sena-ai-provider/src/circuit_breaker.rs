//! Circuit breaker for AI provider resilience.

use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use sena_core::error::CoreError;

/// Circuit breaker states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

/// Circuit breaker for a provider.
pub struct CircuitBreaker {
    state: Arc<RwLock<CircuitState>>,
    failure_count: Arc<RwLock<u32>>,
    success_count: Arc<RwLock<u32>>,
    last_failure_time: Arc<RwLock<Option<Instant>>>,
    config: CircuitBreakerConfig,
}

/// Circuit breaker configuration.
#[derive(Debug, Clone)]
pub struct CircuitBreakerConfig {
    pub failure_threshold: u32,
    pub success_threshold: u32,
    pub timeout: Duration,
    pub half_open_max_calls: u32,
}

impl Default for CircuitBreakerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 5,
            success_threshold: 2,
            timeout: Duration::from_secs(60),
            half_open_max_calls: 3,
        }
    }
}

impl CircuitBreaker {
    pub fn new(config: CircuitBreakerConfig) -> Self {
        Self {
            state: Arc::new(RwLock::new(CircuitState::Closed)),
            failure_count: Arc::new(RwLock::new(0)),
            success_count: Arc::new(RwLock::new(0)),
            last_failure_time: Arc::new(RwLock::new(None)),
            config,
        }
    }

    /// Execute an operation with circuit breaker protection.
    pub async fn execute<F, T>(&self, operation: F) -> Result<T, CoreError>
    where
        F: FnOnce() -> futures::future::BoxFuture<'static, Result<T, CoreError>> + Send,
        T: Send,
    {
        // Check if we can execute
        if !self.can_execute().await {
            return Err(CoreError::CircuitBreakerOpen {
                service: "AI Provider".to_string(),
            });
        }

        // Execute operation
        let result = operation().await;

        // Record result
        match &result {
            Ok(_) => self.on_success().await,
            Err(_) => self.on_failure().await,
        }

        result
    }

    async fn can_execute(&self) -> bool {
        let state = *self.state.read();
        match state {
            CircuitState::Closed => true,
            CircuitState::Open => {
                // Check if timeout has passed
                if let Some(last_failure) = *self.last_failure_time.read() {
                    if last_failure.elapsed() >= self.config.timeout {
                        // Transition to half-open
                        *self.state.write() = CircuitState::HalfOpen;
                        *self.success_count.write() = 0;
                        return true;
                    }
                }
                false
            }
            CircuitState::HalfOpen => {
                // Allow limited calls in half-open
                let success_count = *self.success_count.read();
                success_count < self.config.half_open_max_calls
            }
        }
    }

    async fn on_success(&self) {
        let mut state = self.state.write();
        let mut failures = self.failure_count.write();
        let mut successes = self.success_count.write();

        match *state {
            CircuitState::Closed => {
                *failures = 0;
            }
            CircuitState::HalfOpen => {
                *successes += 1;
                if *successes >= self.config.success_threshold {
                    *state = CircuitState::Closed;
                    *failures = 0;
                    *successes = 0;
                }
            }
            CircuitState::Open => {}
        }
    }

    async fn on_failure(&self) {
        let mut state = self.state.write();
        let mut failures = self.failure_count.write();
        let mut last_failure = self.last_failure_time.write();

        *failures += 1;
        *last_failure = Some(std::time::Instant::now());

        match *state {
            CircuitState::Closed => {
                if *failures >= self.config.failure_threshold {
                    *state = CircuitState::Open;
                }
            }
            CircuitState::HalfOpen => {
                *state = CircuitState::Open;
                *failures = 0;
                *successes = 0;
            }
            CircuitState::Open => {}
        }
    }

    /// Get current state.
    pub fn state(&self) -> CircuitState {
        *self.state.read()
    }

    /// Reset circuit breaker.
    pub fn reset(&self) {
        *self.state.write() = CircuitState::Closed;
        *self.failure_count.write() = 0;
        *self.success_count.write() = 0;
        *self.last_failure_time.write() = None;
    }

    /// Get failure count.
    pub fn failure_count(&self) -> u32 {
        *self.failure_count.read()
    }
}