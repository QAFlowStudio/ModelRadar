use std::sync::{Arc, Mutex};

use modelradar_credentials::CredentialStore;
#[cfg(not(windows))]
use modelradar_credentials::MemoryCredentialStore;
use modelradar_runtime::{CancelRegistry, ModelRuntime, ProviderRegistry};
use modelradar_storage::CatalogRepository;

pub struct AppState {
    pub repository: Arc<Mutex<CatalogRepository>>,
    pub catalog_base_url: String,
    pub credentials: Arc<dyn CredentialStore>,
    pub runtime: Arc<ModelRuntime>,
    pub cancels: CancelRegistry,
}

impl AppState {
    pub fn new(
        repository: CatalogRepository,
        catalog_base_url: String,
        credentials: Arc<dyn CredentialStore>,
        runtime: Arc<ModelRuntime>,
    ) -> Self {
        Self {
            repository: Arc::new(Mutex::new(repository)),
            catalog_base_url,
            credentials,
            runtime,
            cancels: CancelRegistry::new(),
        }
    }
}

#[cfg(windows)]
pub fn default_credential_store() -> Arc<dyn CredentialStore> {
    Arc::new(modelradar_credentials::windows_store::WindowsCredentialStore)
}

#[cfg(not(windows))]
pub fn default_credential_store() -> Arc<dyn CredentialStore> {
    // Non-Windows builds are for source-level checks only; Windows is the shipping target.
    Arc::new(MemoryCredentialStore::default())
}

pub fn default_runtime() -> Arc<ModelRuntime> {
    Arc::new(ModelRuntime::new(ProviderRegistry::new()))
}
