//! Rate limiter for AI provider requests.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use sena_core::error::CoreError;

/// Rate limiter for API requests.
pub struct RateLimiter {
    request_times: Arc<RwLock<VecDeque<Instant>>>,
    token_usage: Arc<RwLock<VecDeque<(Instant, u32)>>>,
    config: RateLimiterConfig,
}

/// Rate limiter configuration.
#[derive(Debug, Clone)]
pub struct RateLimiterConfig {
    pub requests_per_minute: u32,
    pub tokens_per_minute: u32,
    pub burst_allowance: f32,
}

impl Default for RateLimiterConfig {
    fn default() -> Self {
        Self {
            requests_per_minute: 60,
            tokens_per_minute: 100000,
            burst_allowance: 1.5,
        }
    }
}

impl RateLimiter {
    pub fn new(config: RateLimiterConfig) -> Self {
        Self {
            request_times: Arc::new(RwLock::new(VecDeque::new())),
            token_usage: Arc::new(RwLock::new(VecDeque::new())),
            config,
        }
    }

    /// Check if request can proceed.
    pub async fn check_request(&self, estimated_tokens: u32) -> Result<(), CoreError> {
        self.cleanup_old_entries().await;

        let now = Instant::now();
        let mut requests = self.request_times.write();
        let mut tokens = self.token_usage.write();

        // Check request rate
        let rpm_limit = (self.config.requests_per_minute as f32 * self.config.burst_allowance) as usize;
        if requests.len() >= rpm_limit {
            return Err(CoreError::RateLimited {
                service: "AI Provider".to_string(),
            });
        }

        // Check token rate
        let tpm_limit = (self.config.tokens_per_minute as f32 * self.config.burst_allowance) as u32;
        let current_tokens: u32 = tokens.iter().map(|(_, t)| *t).sum();
        if current_tokens + estimated_tokens > tpm_limit {
            return Err(CoreError::RateLimited {
                service: "AI Provider".to_string(),
            });
        }

        // Record request
        requests.push_back(now);
        tokens.push_back((now, estimated_tokens));

        Ok(())
    }

    async fn cleanup_old_entries(&self) {
        let cutoff = Instant::now() - Duration::from_secs(60);
        
        let mut requests = self.request_times.write();
        while let Some(&front) = requests.front() {
            if front < cutoff {
                requests.pop_front();
            } else {
                break;
            }
        }

        let mut tokens = self.token_usage.write();
        while let Some(&(front, _)) = tokens.front() {
            if front < cutoff {
                tokens.pop_front();
            } else {
                break;
            }
        }
    }

    /// Get current request rate.
    pub fn current_rpm(&self) -> u32 {
        let cutoff = Instant::now() - Duration::from_secs(60);
        self.request_times.read()
            .iter()
            .filter(|&&t| t > cutoff)
            .count() as u32
    }

    /// Get current token rate.
    pub fn current_tpm(&self) -> u32 {
        let cutoff = Instant::now() - Duration::from_secs(60);
        self.token_usage.read()
            .iter()
            .filter(|(t, _)| *t > cutoff)
            .map(|(_, tokens)| *tokens)
            .sum()
    }

    /// Get remaining requests this minute.
    pub fn remaining_requests(&self) -> u32 {
        let current = self.current_rpm();
        let limit = (self.config.requests_per_minute as f32 * self.config.burst_allowance) as u32;
        limit.saturating_sub(current)
    }

    /// Get remaining tokens this minute.
    pub fn remaining_tokens(&self) -> u32 {
        let current = self.current_tpm();
        let limit = (self.config.tokens_per_minute as f32 * self.config.burst_allowance) as u32;
        limit.saturating_sub(current)
    }

    /// Reset limiter.
    pub fn reset(&self) {
        self.request_times.write().clear();
        self.token_usage.write().clear();
    }
}