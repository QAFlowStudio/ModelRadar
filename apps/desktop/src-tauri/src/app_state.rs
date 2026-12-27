use std::sync::{Arc, Mutex};

use modelradar_storage::CatalogRepository;

pub struct AppState {
    pub repository: Arc<Mutex<CatalogRepository>>,
    pub catalog_base_url: String,
}

impl AppState {
    pub fn new(repository: CatalogRepository, catalog_base_url: String) -> Self {
        Self {
            repository: Arc::new(Mutex::new(repository)),
            catalog_base_url,
        }
    }
}
