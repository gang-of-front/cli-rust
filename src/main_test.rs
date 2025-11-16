use super::*;
use clap::Parser;

#[test]
fn test_cli_parse_sync_command() {
    let args = vec![
        "gof-cli-rust",
        "microfrontends-sync",
        "--dist",
        "./dist",
        "--org-name",
        "myorg",
        "--project-name",
        "myproject",
        "--hash",
        "abc123",
        "--bucket",
        "my-bucket",
    ];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsSync {
            dist,
            org_name,
            project_name,
            hash,
            bucket,
            ..
        } => {
            assert_eq!(dist, "./dist");
            assert_eq!(org_name, Some("myorg".to_string()));
            assert_eq!(project_name, Some("myproject".to_string()));
            assert_eq!(hash, Some("abc123".to_string()));
            assert_eq!(bucket, Some("my-bucket".to_string()));
        }
        _ => panic!("Expected MicrofrontendsSync command"),
    }
}

#[test]
fn test_cli_parse_sync_command_with_defaults() {
    let args = vec!["gof-cli-rust", "microfrontends-sync"];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsSync { dist, .. } => {
            assert_eq!(dist, "./dist"); // Default value
        }
        _ => panic!("Expected MicrofrontendsSync command"),
    }
}

#[test]
fn test_cli_parse_import_map_command() {
    let args = vec![
        "gof-cli-rust",
        "microfrontends-import-map",
        "--org-name",
        "myorg",
        "--project-name",
        "myproject",
        "--hash",
        "abc123",
        "--bucket",
        "my-bucket",
    ];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsImportMap {
            org_name,
            project_name,
            hash,
            bucket,
            domain_bucket,
            remote_verify,
            ..
        } => {
            assert_eq!(org_name, Some("myorg".to_string()));
            assert_eq!(project_name, Some("myproject".to_string()));
            assert_eq!(hash, Some("abc123".to_string()));
            assert_eq!(bucket, Some("my-bucket".to_string()));
            assert_eq!(domain_bucket, "https://assets.gangoffront.com"); // Default
            assert_eq!(remote_verify, true); // Default
        }
        _ => panic!("Expected MicrofrontendsImportMap command"),
    }
}

#[test]
fn test_cli_parse_import_map_command_with_custom_domain() {
    let args = vec![
        "gof-cli-rust",
        "microfrontends-import-map",
        "--domain-bucket",
        "https://custom.example.com",
    ];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsImportMap {
            domain_bucket,
            remote_verify,
            ..
        } => {
            assert_eq!(domain_bucket, "https://custom.example.com");
            assert_eq!(remote_verify, true); // Default value
        }
        _ => panic!("Expected MicrofrontendsImportMap command"),
    }
}

#[test]
fn test_cli_parse_sync_command_with_all_options() {
    let args = vec![
        "gof-cli-rust",
        "microfrontends-sync",
        "--dist",
        "/custom/dist",
        "--org-name",
        "myorg",
        "--project-name",
        "myproject",
        "--hash",
        "xyz789",
        "--bucket",
        "my-bucket",
        "--s3-endpoint",
        "https://s3.custom.com",
        "--environment",
        "prod",
    ];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsSync {
            dist,
            org_name,
            project_name,
            hash,
            bucket,
            s3_endpoint,
            environment,
        } => {
            assert_eq!(dist, "/custom/dist");
            assert_eq!(org_name, Some("myorg".to_string()));
            assert_eq!(project_name, Some("myproject".to_string()));
            assert_eq!(hash, Some("xyz789".to_string()));
            assert_eq!(bucket, Some("my-bucket".to_string()));
            assert_eq!(s3_endpoint, Some("https://s3.custom.com".to_string()));
            assert_eq!(environment, Some("prod".to_string()));
        }
        _ => panic!("Expected MicrofrontendsSync command"),
    }
}

#[test]
fn test_cli_parse_import_map_command_with_all_options() {
    let args = vec![
        "gof-cli-rust",
        "microfrontends-import-map",
        "--org-name",
        "myorg",
        "--project-name",
        "myproject",
        "--hash",
        "xyz789",
        "--bucket",
        "my-bucket",
        "--s3-endpoint",
        "https://s3.custom.com",
        "--domain-bucket",
        "https://custom.example.com",
        "--environment",
        "stg",
    ];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsImportMap {
            org_name,
            project_name,
            hash,
            bucket,
            s3_endpoint,
            domain_bucket,
            remote_verify,
            environment,
        } => {
            assert_eq!(org_name, Some("myorg".to_string()));
            assert_eq!(project_name, Some("myproject".to_string()));
            assert_eq!(hash, Some("xyz789".to_string()));
            assert_eq!(bucket, Some("my-bucket".to_string()));
            assert_eq!(s3_endpoint, Some("https://s3.custom.com".to_string()));
            assert_eq!(domain_bucket, "https://custom.example.com");
            assert_eq!(remote_verify, true); // Default value
            assert_eq!(environment, Some("stg".to_string()));
        }
        _ => panic!("Expected MicrofrontendsImportMap command"),
    }
}

#[test]
fn test_cli_parse_invalid_command() {
    let args = vec!["gof-cli-rust", "invalid-command"];

    let result = Cli::try_parse_from(args);
    assert!(result.is_err());
}

#[test]
fn test_cli_parse_missing_subcommand() {
    let args = vec!["gof-cli-rust"];

    let result = Cli::try_parse_from(args);
    assert!(result.is_err());
}

#[test]
fn test_cli_parse_sync_with_optional_fields_none() {
    let args = vec!["gof-cli-rust", "microfrontends-sync", "--dist", "./dist"];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsSync {
            org_name,
            project_name,
            hash,
            bucket,
            s3_endpoint,
            environment,
            ..
        } => {
            assert_eq!(org_name, None);
            assert_eq!(project_name, None);
            assert_eq!(hash, None);
            assert_eq!(bucket, None);
            assert_eq!(s3_endpoint, None);
            assert_eq!(environment, None);
        }
        _ => panic!("Expected MicrofrontendsSync command"),
    }
}

#[test]
fn test_cli_parse_import_map_with_optional_fields_none() {
    let args = vec!["gof-cli-rust", "microfrontends-import-map"];

    let cli = Cli::try_parse_from(args).unwrap();

    match cli.command {
        Commands::MicrofrontendsImportMap {
            org_name,
            project_name,
            hash,
            bucket,
            s3_endpoint,
            environment,
            domain_bucket,
            remote_verify,
        } => {
            assert_eq!(org_name, None);
            assert_eq!(project_name, None);
            assert_eq!(hash, None);
            assert_eq!(bucket, None);
            assert_eq!(s3_endpoint, None);
            assert_eq!(environment, None);
            assert_eq!(domain_bucket, "https://assets.gangoffront.com"); // Default
            assert_eq!(remote_verify, true); // Default
        }
        _ => panic!("Expected MicrofrontendsImportMap command"),
    }
}

