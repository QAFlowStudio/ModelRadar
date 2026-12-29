use std::collections::HashMap;
use std::path::Path;

use modelradar_catalog_sync::{assemble_catalog, SyncError};
use modelradar_domain::{Catalog, ALLOWED_MANIFEST_PATHS};
use modelradar_storage::CatalogRepository;

fn bundled_bytes() -> (Vec<u8>, HashMap<String, Vec<u8>>) {
    let manifest = include_str!("../../../../catalog/manifest.json")
        .as_bytes()
        .to_vec();
    let mut files = HashMap::new();
    for path in ALLOWED_MANIFEST_PATHS {
        let content = match path {
            "providers.json" => include_str!("../../../../catalog/providers.json"),
            "models.json" => include_str!("../../../../catalog/models.json"),
            "access-options.json" => include_str!("../../../../catalog/access-options.json"),
            "evidence.json" => include_str!("../../../../catalog/evidence.json"),
            "changelog.json" => include_str!("../../../../catalog/changelog.json"),
            _ => unreachable!("manifest whitelist guarantees known catalog files"),
        };
        files.insert(path.to_owned(), content.as_bytes().to_vec());
    }
    (manifest, files)
}

pub fn bundled_catalog() -> Result<Catalog, SyncError> {
    let (manifest, files) = bundled_bytes();
    assemble_catalog(&manifest, &files)
}

pub fn bootstrap_repository(data_dir: &Path) -> Result<CatalogRepository, String> {
    std::fs::create_dir_all(data_dir)
        .map_err(|err| format!("unable_to_create_app_data_dir: {err}"))?;
    let mut repo = CatalogRepository::open(&data_dir.join("modelradar.sqlite"))
        .map_err(|err| format!("unable_to_open_database: {err}"))?;
    if repo
        .catalog_version()
        .map_err(|err| format!("unable_to_read_catalog_version: {err}"))?
        .is_none()
    {
        let seed = bundled_catalog().map_err(|err| err.safe_diagnostic)?;
        repo.replace_catalog(&seed)
            .map_err(|err| format!("unable_to_import_bundled_catalog: {err}"))?;
    }
    Ok(repo)
}

#[cfg(test)]
mod tests {
    use super::bundled_catalog;

    #[test]
    fn bundled_seed_catalog_is_integral_and_unverified() {
        let catalog = bundled_catalog().unwrap();
        assert_eq!(catalog.manifest.catalog_version, 1);
        assert!(catalog
            .access_options
            .iter()
            .all(|o| !o.is_confirmed_free_api()));
    }
}
