//! Provider manager for handling multiple AI providers.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::error::CoreError;
use crate::traits::*;

/// Provider manager for managing multiple AI providers.
pub struct ProviderManager {
    providers: Arc<RwLock<HashMap<ProviderType, Arc<dyn AIProvider>>>>,
    primary: Arc<RwLock<Option<ProviderType>>>,
    fallback_order: Arc<RwLock<Vec<ProviderType>>>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self {
            providers: Arc::new(RwLock::new(HashMap::new())),
            primary: Arc::new(RwLock::new(None)),
            fallback_order: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Register a provider.
    pub fn register(&self, provider: Arc<dyn AIProvider>) {
        let provider_type = provider.provider_type();
        self.providers.write().insert(provider_type, provider);
    }

    /// Unregister a provider.
    pub fn unregister(&self, provider_type: ProviderType) {
        self.providers.write().remove(&provider_type);
    }

    /// Get a provider by type.
    pub fn get_provider(&self, provider_type: ProviderType) -> Option<Arc<dyn AIProvider>> {
        self.providers.read().get(&provider_type).cloned()
    }

    /// Set primary provider.
    pub fn set_primary(&self, provider_type: ProviderType) {
        *self.primary.write() = Some(provider_type);
    }

    /// Get primary provider.
    pub fn get_primary(&self) -> Option<ProviderType> {
        *self.primary.read()
    }

    /// Set fallback order.
    pub fn set_fallback_order(&self, order: Vec<ProviderType>) {
        *self.fallback_order.write() = order;
    }

    /// Get fallback order.
    pub fn get_fallback_order(&self) -> Vec<ProviderType> {
        self.fallback_order.read().clone()
    }

    /// Get all registered providers.
    pub fn list_providers(&self) -> Vec<ProviderType> {
        self.providers.read().keys().cloned().collect()
    }

    /// Check if provider is registered.
    pub fn has_provider(&self, provider_type: ProviderType) -> bool {
        self.providers.read().contains_key(&provider_type)
    }

    /// Get available provider with fallback.
    pub async fn get_available_provider(&self, preferred: Option<ProviderType>) -> Result<Arc<dyn AIProvider>, CoreError> {
        // Try preferred first
        if let Some(p) = preferred {
            if let Some(provider) = self.get_provider(p) {
                if provider.is_available() {
                    if provider.health_check().await.unwrap_or(false) {
                        return Ok(provider);
                    }
                }
            }

        // Try primary
        if let Some(primary) = self.get_primary() {
            if let Some(provider) = self.get_provider(primary) {
                if provider.is_available() {
                    if provider.health_check().await.unwrap_or(false) {
                        return Ok(provider);
                    }
                }
            }

        // Try fallback order
        for provider_type in self.get_fallback_order() {
            if let Some(provider) = self.get_provider(provider_type) {
                if provider.is_available() {
                    if provider.health_check().await.unwrap_or(false) {
                        return Ok(provider);
                    }
                }
            }
        }

        // Try any available
        for provider in self.providers.read().values() {
            if provider.is_available() {
                if provider.health_check().await.unwrap_or(false) {
                    return Ok(provider.clone());
                }
            }
        }

        Err(CoreError::LlmProviderUnavailable {
            provider: "all".to_string(),
        })
    }

    /// Execute with fallback.
    pub async fn execute_with_fallback<F, T>(
        &self,
        preferred: Option<ProviderType>,
        operation: F,
    ) -> Result<T, CoreError>
    where
        F: Fn(Arc<dyn AIProvider>) -> futures::future::BoxFuture<'static, Result<T, CoreError>> + Send + Sync,
        T: Send,
    {
        let provider = self.get_available_provider(preferred).await?;
        
        match operation(provider.clone()).await {
            Ok(result) => Ok(result),
            Err(e) => {
                // Try fallback providers
                for fallback_type in self.get_fallback_order() {
                    if fallback_type == provider.provider_type() {
                        continue;
                    }
                    if let Some(fallback) = self.get_provider(fallback_type) {
                        if fallback.is_available() {
                            if let Ok(result) = operation(fallback.clone()).await {
                                return Ok(result);
                            }
                        }
                    }
                }
                Err(e)
            }
        }
    }
}

impl Default for ProviderManager {
    fn default() -> Self {
        Self::new()
    }
}