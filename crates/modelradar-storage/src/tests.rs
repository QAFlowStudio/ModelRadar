use modelradar_domain::{
    Catalog, CatalogQuery, ChangelogEntry, FreeType, Provider, VerificationStatus,
};

use crate::migrations::{current_version, MIGRATIONS};
use crate::repository::{CatalogRepository, LibraryItem, LibraryTarget};

fn seed_catalog() -> Catalog {
    Catalog {
        manifest: serde_json::from_str(include_str!("../../../catalog/manifest.json")).unwrap(),
        providers: serde_json::from_str(include_str!("../../../catalog/providers.json")).unwrap(),
        models: serde_json::from_str(include_str!("../../../catalog/models.json")).unwrap(),
        access_options: serde_json::from_str(include_str!("../../../catalog/access-options.json"))
            .unwrap(),
        evidence: serde_json::from_str(include_str!("../../../catalog/evidence.json")).unwrap(),
        changelog: serde_json::from_str(include_str!("../../../catalog/changelog.json")).unwrap(),
    }
}

#[test]
fn migrations_are_repeatable_and_idempotent() {
    let mut repo = CatalogRepository::in_memory().unwrap();
    assert_eq!(
        current_version(repo.connection()).unwrap(),
        MIGRATIONS.len() as u64
    );
    assert_eq!(repo.apply_pending_migrations().unwrap(), 0);
    assert_eq!(
        current_version(repo.connection()).unwrap(),
        MIGRATIONS.len() as u64
    );
}

#[test]
fn replace_catalog_imports_and_updates_entire_catalog() {
    let mut repo = CatalogRepository::in_memory().unwrap();
    let seed = seed_catalog();
    repo.replace_catalog(&seed).unwrap();

    assert_eq!(repo.catalog_version().unwrap(), Some(1));
    assert_eq!(repo.list_items(&CatalogQuery::default()).unwrap().len(), 3);
    let detail = repo.get_detail("gpt-4o-mini").unwrap().unwrap();
    assert_eq!(detail.model.model_id, "gpt-4o-mini");
    assert_eq!(detail.providers.len(), 1);
    assert_eq!(detail.access_options.len(), 1);
    assert_eq!(detail.evidence.len(), 2);

    let mut updated = seed.clone();
    updated.manifest.catalog_version = 2;
    updated.providers.push(Provider {
        provider_id: "alt-provider".to_owned(),
        name: "Alternate Provider".to_owned(),
        official_url: "https://alt.example.com/".to_owned(),
        docs_url: None,
        pricing_url: None,
        status: modelradar_domain::ProviderStatus::Active,
        updated_at: None,
    });
    let mut second_option = seed.access_options[0].clone();
    second_option.access_option_id = "alt-gpt-4o-mini-api".to_owned();
    second_option.provider_id = "alt-provider".to_owned();
    second_option.free_type = FreeType::FreeWebOnly;
    second_option.access_type = modelradar_domain::AccessType::Web;
    second_option.api_protocol = None;
    second_option.base_url = None;
    second_option.evidence_ids.clear();
    updated.access_options.push(second_option);
    updated.changelog.push(ChangelogEntry {
        catalog_version: 2,
        published_at: None,
        summary: "Second version".to_owned(),
    });

    repo.replace_catalog(&updated).unwrap();
    assert_eq!(repo.catalog_version().unwrap(), Some(2));
    assert_eq!(repo.list_items(&CatalogQuery::default()).unwrap().len(), 4);
    let detail = repo.get_detail("gpt-4o-mini").unwrap().unwrap();
    assert_eq!(detail.providers.len(), 2);
}

#[test]
fn invalid_catalog_does_not_modify_existing_data() {
    let mut repo = CatalogRepository::in_memory().unwrap();
    let seed = seed_catalog();
    repo.replace_catalog(&seed).unwrap();

    let mut broken = seed.clone();
    broken.manifest.catalog_version = 2;
    broken.access_options[0].free_type = FreeType::FreeWebOnly; // invalid with access_type=api
    assert!(repo.replace_catalog(&broken).is_err());

    assert_eq!(repo.catalog_version().unwrap(), Some(1));
    assert_eq!(repo.list_items(&CatalogQuery::default()).unwrap().len(), 3);
}

#[test]
fn search_and_filters_are_consistent_with_detail() {
    let mut repo = CatalogRepository::in_memory().unwrap();
    repo.replace_catalog(&seed_catalog()).unwrap();

    let by_text = repo
        .list_items(&CatalogQuery {
            text: Some("haiku".to_owned()),
            ..CatalogQuery::default()
        })
        .unwrap();
    assert_eq!(by_text.len(), 1);
    assert_eq!(by_text[0].model_id, "claude-3-5-haiku");

    let by_provider = repo
        .list_items(&CatalogQuery {
            provider_id: Some("openai".to_owned()),
            ..CatalogQuery::default()
        })
        .unwrap();
    assert_eq!(by_provider.len(), 1);
    assert_eq!(by_provider[0].access_option_id, "openai-gpt-4o-mini-api");

    let by_status = repo
        .list_items(&CatalogQuery {
            verification_status: Some(VerificationStatus::Verified),
            ..CatalogQuery::default()
        })
        .unwrap();
    assert!(by_status.is_empty());

    let unknown = repo.get_detail("does-not-exist").unwrap();
    assert!(unknown.is_none());
}

#[test]
fn library_data_survives_catalog_refresh() {
    let mut repo = CatalogRepository::in_memory().unwrap();
    repo.replace_catalog(&seed_catalog()).unwrap();

    let item = LibraryItem {
        target_type: LibraryTarget::Model,
        target_id: "gpt-4o-mini".to_owned(),
        is_favorite: true,
        note: Some("Personal note".to_owned()),
        tags: vec!["coding".to_owned()],
        updated_at: "2026-12-27T00:00:00Z".to_owned(),
    };
    repo.upsert_library_item(&item).unwrap();

    let mut refreshed = seed_catalog();
    refreshed.manifest.catalog_version = 2;
    repo.replace_catalog(&refreshed).unwrap();

    assert_eq!(repo.list_favorites().unwrap(), vec![item]);
    assert_eq!(repo.catalog_version().unwrap(), Some(2));
}

#[test]
fn reopening_database_preserves_catalog() {
    let path = std::env::temp_dir().join(format!(
        "modelradar-storage-test-{}.sqlite",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);

    {
        let mut repo = CatalogRepository::open(&path).unwrap();
        repo.replace_catalog(&seed_catalog()).unwrap();
    }
    {
        let repo = CatalogRepository::open(&path).unwrap();
        assert_eq!(repo.catalog_version().unwrap(), Some(1));
        assert_eq!(repo.list_items(&CatalogQuery::default()).unwrap().len(), 3);
    }
    let _ = std::fs::remove_file(&path);
}
