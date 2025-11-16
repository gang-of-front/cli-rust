use super::*;
use std::path::Path;

#[test]
fn test_build_s3_key_simple() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    let relative_path = Path::new("main.js");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/main.js"
    );
}

#[test]
fn test_build_s3_key_nested_path() {
    let s3_base_path = "microfrontends/dev/myorg/myproject/xyz789";
    let relative_path = Path::new("assets/js/main.js");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    assert_eq!(
        s3_key,
        "microfrontends/dev/myorg/myproject/xyz789/assets/js/main.js"
    );
}

#[test]
fn test_build_s3_key_windows_path() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    let relative_path = Path::new("assets\\js\\main.js");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    // Deve normalizar caminhos do Windows (substituir \ por /)
    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/assets/js/main.js"
    );
    assert!(!s3_key.contains('\\'));
}

#[test]
fn test_build_s3_key_multiple_backslashes() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    let relative_path = Path::new("assets\\css\\styles\\main.css");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    // Deve normalizar todos os backslashes
    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/assets/css/styles/main.css"
    );
    assert!(!s3_key.contains('\\'));
}

#[test]
fn test_build_s3_key_empty_relative_path() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    let relative_path = Path::new("");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    // Deve adicionar apenas a barra final
    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/"
    );
}

#[test]
fn test_build_s3_key_different_environments() {
    let environments = ["dev", "stg", "prod"];

    for env in environments.iter() {
        let s3_base_path = format!("microfrontends/{}/myorg/myproject/abc123", env);
        let relative_path = Path::new("main.js");

        let s3_key = build_s3_key(&s3_base_path, relative_path);

        assert!(s3_key.contains(env));
        assert!(s3_key.ends_with("main.js"));
    }
}

#[test]
fn test_build_s3_key_special_characters_in_filename() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    let relative_path = Path::new("main-v1.2.3.js");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/main-v1.2.3.js"
    );
}

#[test]
fn test_build_s3_key_mixed_separators() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    // Caminho com mistura de / e \ (caso raro mas possível)
    let relative_path = Path::new("assets/js\\main.js");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    // Deve normalizar todos os separadores para /
    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/assets/js/main.js"
    );
    assert!(!s3_key.contains('\\'));
}

#[test]
fn test_build_s3_key_long_path() {
    let s3_base_path = "microfrontends/prod/myorg/myproject/abc123";
    let relative_path = Path::new("very/long/nested/path/to/the/file.js");

    let s3_key = build_s3_key(s3_base_path, relative_path);

    assert_eq!(
        s3_key,
        "microfrontends/prod/myorg/myproject/abc123/very/long/nested/path/to/the/file.js"
    );
    assert!(s3_key.contains("very/long/nested/path/to/the/file.js"));
}

