use super::ProjectConfig;

#[test]
fn test_s3_path() {
    let config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());

    assert_eq!(
        config.s3_path("prod", "abc123"),
        "microfrontends/prod/myorg/myproject/abc123"
    );
}

#[test]
fn test_service_url() {
    let config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());

    let url =
        config.service_url("https://assets.example.com", "prod", "abc123");
    assert!(url.contains("microfrontends/prod/myorg/myproject/abc123"));
}

#[test]
fn test_service_url_with_trailing_slash() {
    let config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());

    let url =
        config.service_url("https://assets.example.com/", "prod", "abc123");
    // Verifica que não há // duplo no caminho (após o domínio)
    let path_part = url.splitn(2, "://").nth(1).unwrap();
    assert!(
        !path_part.contains("//"),
        "URL não deve ter // duplo no caminho: {}",
        url
    );
    assert!(url.starts_with("https://assets.example.com/"));
}

#[test]
fn test_s3_path_removes_at_symbol() {
    // Testa que o @ é removido do caminho S3
    let config = ProjectConfig::new(
        "@gang-of-front".to_string(),
        "articles-app".to_string(),
    );

    let path = config.s3_path("dev", "rust-v1");
    // O @ deve ser removido e convertido para kebab-case
    assert_eq!(
        path,
        "microfrontends/dev/gang-of-front/articles-app/rust-v1"
    );
    assert!(!path.contains("@"), "Caminho S3 não deve conter @");
}

#[test]
fn test_s3_path_normalizes_to_kebab_case() {
    // Testa que nomes são normalizados para kebab-case
    let config = ProjectConfig::new(
        "MyOrganization".to_string(),
        "MyProject".to_string(),
    );

    let path = config.s3_path("prod", "hash123");
    assert_eq!(
        path,
        "microfrontends/prod/my-organization/my-project/hash123"
    );
}

#[test]
fn test_s3_path_preserves_original_names_for_import_map() {
    // Testa que os nomes originais (com @) são preservados para o import-map
    // mas normalizados para o caminho S3
    let config = ProjectConfig::new(
        "@gang-of-front".to_string(),
        "articles-app".to_string(),
    );

    // O caminho S3 deve ter o @ removido
    let s3_path = config.s3_path("dev", "hash");
    assert!(!s3_path.contains("@"));
    assert_eq!(
        s3_path,
        "microfrontends/dev/gang-of-front/articles-app/hash"
    );

    // Mas os nomes originais devem estar disponíveis para o import-map
    assert_eq!(config.org_name, "@gang-of-front");
    assert_eq!(config.project_name, "articles-app");
}
