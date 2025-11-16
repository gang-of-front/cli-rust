use super::*;
use crate::config::ProjectConfig;
use serde_json::json;

#[test]
fn test_build_entry_file_url() {
    let project_config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());

    let url = build_entry_file_url(
        &project_config,
        "https://assets.example.com",
        "prod",
        "abc123",
        "myorg",
        "myproject",
    )
    .unwrap();

    assert!(url.contains("myorg-myproject.js"));
    assert!(url.contains("microfrontends/prod/myorg/myproject/abc123"));
    assert!(url.starts_with("https://assets.example.com/"));
}

#[test]
fn test_build_entry_file_url_with_at_symbol() {
    let project_config =
        ProjectConfig::new("@myorg".to_string(), "myproject".to_string());

    let url = build_entry_file_url(
        &project_config,
        "https://assets.example.com",
        "prod",
        "abc123",
        "@myorg",
        "myproject",
    )
    .unwrap();

    // Verifica que o @ foi removido do nome do arquivo
    assert!(url.contains("myorg-myproject.js"));
    assert!(!url.contains("@myorg-myproject.js"));
}

#[test]
fn test_build_entry_file_url_different_orgs() {
    let project_config =
        ProjectConfig::new("company".to_string(), "app".to_string());

    let url = build_entry_file_url(
        &project_config,
        "https://cdn.example.com",
        "dev",
        "xyz789",
        "company",
        "app",
    )
    .unwrap();

    assert_eq!(
        url,
        "https://cdn.example.com/microfrontends/dev/company/app/xyz789/company-app.js"
    );
}

#[test]
fn test_update_import_map_new_entry() {
    let mut imports = std::collections::HashMap::new();
    let project_config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());
    let entry_url = "https://example.com/myorg-myproject.js";

    let old_value =
        update_import_map(&mut imports, &project_config, entry_url);

    // Não deve ter valor antigo (nova entrada)
    assert!(old_value.is_none());

    // Deve ter adicionado a nova entrada
    let service_name = "myorg/myproject";
    assert!(imports.contains_key(service_name));
    assert_eq!(
        imports.get(service_name).unwrap().as_str().unwrap(),
        entry_url
    );
}

#[test]
fn test_update_import_map_existing_entry() {
    let mut imports = std::collections::HashMap::new();
    let project_config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());
    let old_url = "https://example.com/old-url.js";
    let new_url = "https://example.com/new-url.js";

    // Adiciona entrada antiga
    imports.insert("myorg/myproject".to_string(), json!(old_url));

    // Atualiza com nova URL
    let old_value =
        update_import_map(&mut imports, &project_config, new_url);

    // Deve retornar o valor antigo
    assert!(old_value.is_some());
    assert_eq!(old_value.unwrap().as_str().unwrap(), old_url);

    // Deve ter atualizado para a nova URL
    assert_eq!(
        imports.get("myorg/myproject").unwrap().as_str().unwrap(),
        new_url
    );
}

#[test]
fn test_update_import_map_multiple_services() {
    let mut imports = std::collections::HashMap::new();

    // Adiciona primeiro serviço
    let config1 =
        ProjectConfig::new("org1".to_string(), "proj1".to_string());
    update_import_map(
        &mut imports,
        &config1,
        "https://example.com/org1-proj1.js",
    );

    // Adiciona segundo serviço
    let config2 =
        ProjectConfig::new("org2".to_string(), "proj2".to_string());
    update_import_map(
        &mut imports,
        &config2,
        "https://example.com/org2-proj2.js",
    );

    // Ambos devem estar presentes
    assert_eq!(imports.len(), 2);
    assert!(imports.contains_key("org1/proj1"));
    assert!(imports.contains_key("org2/proj2"));
}

#[test]
fn test_update_import_map_service_name_format() {
    let mut imports = std::collections::HashMap::new();
    let project_config =
        ProjectConfig::new("myorg".to_string(), "myproject".to_string());
    let entry_url = "https://example.com/file.js";

    update_import_map(&mut imports, &project_config, entry_url);

    // Verifica que o formato do service_name é org/project
    assert!(imports.contains_key("myorg/myproject"));
    assert!(!imports.contains_key("myorg-myproject"));
}

#[test]
fn test_parse_import_map_json_empty() {
    // Testa a função real de parsing para import-map vazio
    let empty_json = json!({
        "imports": {}
    });

    let imports = super::parse_import_map_json(&empty_json);

    assert!(imports.is_empty());
}

#[test]
fn test_parse_import_map_json_existing() {
    // Testa a função real de parsing para import-map existente
    let existing_json = json!({
        "imports": {
            "myorg/myproject": "https://example.com/file.js",
            "otherorg/otherproject": "https://example.com/other.js"
        }
    });

    let imports = super::parse_import_map_json(&existing_json);

    assert_eq!(imports.len(), 2);
    assert_eq!(
        imports.get("myorg/myproject").unwrap().as_str().unwrap(),
        "https://example.com/file.js"
    );
    assert_eq!(
        imports
            .get("otherorg/otherproject")
            .unwrap()
            .as_str()
            .unwrap(),
        "https://example.com/other.js"
    );
}

#[test]
fn test_parse_import_map_json_missing_imports_key() {
    // Testa comportamento quando a chave "imports" não existe
    let json_without_imports = json!({
        "other_key": "value"
    });

    let imports = super::parse_import_map_json(&json_without_imports);

    assert!(imports.is_empty());
}

#[test]
fn test_parse_import_map_json_invalid_structure() {
    // Testa comportamento quando "imports" não é um objeto
    let invalid_json = json!({
        "imports": "not an object"
    });

    let imports = super::parse_import_map_json(&invalid_json);

    assert!(imports.is_empty());
}

#[test]
fn test_build_import_map_json_structure() {
    // Testa a função real de construção do JSON do import-map
    use std::collections::HashMap;

    let mut imports = HashMap::new();
    imports.insert(
        "myorg/myproject".to_string(),
        json!("https://example.com/file.js"),
    );

    // Chama a função real
    let new_json = super::build_import_map_json(&imports);

    // Verifica estrutura
    assert!(new_json.is_object());
    assert!(new_json.get("imports").is_some());

    let json_string = serde_json::to_string_pretty(&new_json).unwrap();
    assert!(json_string.contains("myorg/myproject"));
    assert!(json_string.contains("https://example.com/file.js"));
}

#[test]
fn test_build_import_map_json_empty() {
    // Testa construção com imports vazios
    use std::collections::HashMap;

    let imports = HashMap::new();
    let new_json = super::build_import_map_json(&imports);

    assert!(new_json.is_object());
    assert!(new_json.get("imports").is_some());
    
    let imports_value = new_json.get("imports").unwrap();
    assert!(imports_value.is_object());
    assert_eq!(imports_value.as_object().unwrap().len(), 0);
}

#[test]
fn test_build_import_map_json_multiple_entries() {
    // Testa construção com múltiplas entradas
    use std::collections::HashMap;

    let mut imports = HashMap::new();
    imports.insert(
        "org1/proj1".to_string(),
        json!("https://example.com/org1-proj1.js"),
    );
    imports.insert(
        "org2/proj2".to_string(),
        json!("https://example.com/org2-proj2.js"),
    );
    imports.insert(
        "org3/proj3".to_string(),
        json!("https://example.com/org3-proj3.js"),
    );

    let new_json = super::build_import_map_json(&imports);

    let json_string = serde_json::to_string_pretty(&new_json).unwrap();
    assert!(json_string.contains("org1/proj1"));
    assert!(json_string.contains("org2/proj2"));
    assert!(json_string.contains("org3/proj3"));
    assert!(json_string.contains("https://example.com/org1-proj1.js"));
    assert!(json_string.contains("https://example.com/org2-proj2.js"));
    assert!(json_string.contains("https://example.com/org3-proj3.js"));
}

#[test]
fn test_build_entry_file_url_special_characters() {
    let project_config = ProjectConfig::new(
        "org-name".to_string(),
        "project_name".to_string(),
    );

    let url = build_entry_file_url(
        &project_config,
        "https://assets.example.com",
        "prod",
        "abc123",
        "org-name",
        "project_name",
    )
    .unwrap();

    // Verifica que caracteres especiais são normalizados para kebab-case
    assert!(url.contains("org-name-project-name.js"));
}

#[test]
fn test_normalize_to_kebab_case_camel_case() {
    // Testa conversão de CamelCase para kebab-case
    assert_eq!(super::normalize_to_kebab_case("myProject"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("MyProject"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("myProjectName"), "my-project-name");
    assert_eq!(super::normalize_to_kebab_case("XMLHttpRequest"), "xml-http-request");
}

#[test]
fn test_normalize_to_kebab_case_special_characters() {
    // Testa substituição de caracteres especiais
    assert_eq!(super::normalize_to_kebab_case("my_project"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("my project"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("my@project"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("my.project"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("my#project"), "my-project");
}

#[test]
fn test_normalize_to_kebab_case_at_symbol() {
    // Testa remoção do @ no início
    assert_eq!(super::normalize_to_kebab_case("@myorg"), "myorg");
    assert_eq!(super::normalize_to_kebab_case("@myOrg"), "my-org");
    assert_eq!(super::normalize_to_kebab_case("@@myorg"), "myorg");
}

#[test]
fn test_normalize_to_kebab_case_already_kebab() {
    // Testa que kebab-case já existente permanece igual
    assert_eq!(super::normalize_to_kebab_case("my-project"), "my-project");
    assert_eq!(super::normalize_to_kebab_case("my-org-name"), "my-org-name");
}

#[test]
fn test_normalize_to_kebab_case_mixed() {
    // Testa casos mistos
    assert_eq!(super::normalize_to_kebab_case("myProject_name"), "my-project-name");
    assert_eq!(super::normalize_to_kebab_case("MyProject-Name"), "my-project-name");
    assert_eq!(super::normalize_to_kebab_case("myProject Name"), "my-project-name");
}

#[test]
fn test_normalize_to_kebab_case_edge_cases() {
    // Testa casos extremos
    assert_eq!(super::normalize_to_kebab_case(""), "");
    assert_eq!(super::normalize_to_kebab_case("@"), "");
    assert_eq!(super::normalize_to_kebab_case("---"), "");
    assert_eq!(super::normalize_to_kebab_case("a"), "a");
    assert_eq!(super::normalize_to_kebab_case("A"), "a");
    assert_eq!(super::normalize_to_kebab_case("ABC"), "abc");
}

#[test]
fn test_normalize_to_kebab_case_numbers() {
    // Testa com números
    // Nota: convert_case adiciona hífens entre letras e números (comportamento padrão de kebab-case)
    assert_eq!(super::normalize_to_kebab_case("project1"), "project-1");
    assert_eq!(super::normalize_to_kebab_case("project1Name"), "project-1-name");
    assert_eq!(super::normalize_to_kebab_case("1project"), "1-project");
}

