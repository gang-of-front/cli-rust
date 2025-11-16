use clap::{Parser, Subcommand};
use colored::*;

// Re-exporta os módulos da biblioteca para uso no binário
use gof_cli_rust::*;

use commands::{import_map, sync};

#[cfg(test)]
mod main_test;

#[derive(Parser)]
#[command(name = "gof-cli-rust")]
#[command(about = "CLI tool to generate and manage frontend microfrontends using Single SPA and more", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Synchronizes your built microfrontend files to S3
    MicrofrontendsSync {
        /// Dist folder path
        #[arg(long, default_value = "./dist")]
        dist: String,

        /// Organization name
        #[arg(long)]
        org_name: Option<String>,

        /// Project name
        #[arg(long)]
        project_name: Option<String>,

        /// Hash to locate files
        #[arg(long)]
        hash: Option<String>,

        /// S3 bucket name
        #[arg(long)]
        bucket: Option<String>,

        /// S3 endpoint URL
        #[arg(long)]
        s3_endpoint: Option<String>,

        /// Environment to deploy to (dev, stg, or prod)
        #[arg(long)]
        environment: Option<String>,
    },

    /// Updates the import-map.json file in S3 to register your microfrontend
    MicrofrontendsImportMap {
        /// Organization name
        #[arg(long)]
        org_name: Option<String>,

        /// Project name
        #[arg(long)]
        project_name: Option<String>,

        /// Hash to locate files
        #[arg(long)]
        hash: Option<String>,

        /// S3 bucket name
        #[arg(long)]
        bucket: Option<String>,

        /// S3 endpoint URL
        #[arg(long)]
        s3_endpoint: Option<String>,

        /// Public domain of bucket
        #[arg(long, default_value = "https://assets.gangoffront.com")]
        domain_bucket: String,

        /// Enable remote file verification
        #[arg(long, default_value = "true")]
        remote_verify: bool,

        /// Environment to update (dev, stg, or prod)
        #[arg(long)]
        environment: Option<String>,
    },
}

/// Executa o comando MicrofrontendsSync.
///
/// # Arguments
///
/// * `dist` - Caminho da pasta dist
/// * `org_name` - Nome da organização
/// * `project_name` - Nome do projeto
/// * `hash` - Hash para localizar arquivos
/// * `bucket` - Nome do bucket S3
/// * `s3_endpoint` - Endpoint S3 customizado
/// * `environment` - Ambiente de deploy
pub async fn execute_sync(
    dist: String,
    org_name: Option<String>,
    project_name: Option<String>,
    hash: Option<String>,
    bucket: Option<String>,
    s3_endpoint: Option<String>,
    environment: Option<String>,
) -> anyhow::Result<()> {
    println!("{}", "🚀 Microfrontends Sync".bright_cyan().bold());
    sync::run(
        dist,
        org_name,
        project_name,
        hash,
        bucket,
        s3_endpoint,
        environment,
    )
    .await
}

/// Executa o comando MicrofrontendsImportMap.
///
/// # Arguments
///
/// * `org_name` - Nome da organização
/// * `project_name` - Nome do projeto
/// * `hash` - Hash para localizar arquivos
/// * `bucket` - Nome do bucket S3
/// * `s3_endpoint` - Endpoint S3 customizado
/// * `domain_bucket` - Domínio público do bucket
/// * `remote_verify` - Habilitar verificação remota
/// * `environment` - Ambiente de deploy
pub async fn execute_import_map(
    org_name: Option<String>,
    project_name: Option<String>,
    hash: Option<String>,
    bucket: Option<String>,
    s3_endpoint: Option<String>,
    domain_bucket: String,
    remote_verify: bool,
    environment: Option<String>,
) -> anyhow::Result<()> {
    println!("{}", "📦 Microfrontends Import Map".bright_cyan().bold());
    import_map::run(
        org_name,
        project_name,
        hash,
        bucket,
        s3_endpoint,
        domain_bucket,
        remote_verify,
        environment,
    )
    .await
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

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
            execute_sync(
                dist,
                org_name,
                project_name,
                hash,
                bucket,
                s3_endpoint,
                environment,
            )
            .await?;
        }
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
            execute_import_map(
                org_name,
                project_name,
                hash,
                bucket,
                s3_endpoint,
                domain_bucket,
                remote_verify,
                environment,
            )
            .await?;
        }
    }

    Ok(())
}
