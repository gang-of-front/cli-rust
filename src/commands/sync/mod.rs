use crate::config::ProjectConfig;
use crate::s3::S3Service;
use crate::utils;
use colored::*;
use inquire::{Select, Text};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod sync_test;

const ENVIRONMENTS: &[&str] = &["dev", "stg", "prod"];

/// Executa a sincronização de arquivos para o S3.
///
/// # Arguments
///
/// * `dist` - Caminho da pasta dist com os arquivos a serem enviados
/// * `org_name` - Nome da organização (opcional, será solicitado se não fornecido)
/// * `project_name` - Nome do projeto (opcional, será solicitado se não fornecido)
/// * `hash` - Hash para localizar os arquivos (opcional, será solicitado se não fornecido)
/// * `bucket` - Nome do bucket S3 (opcional, será solicitado se não fornecido)
/// * `s3_endpoint` - Endpoint S3 customizado (opcional)
/// * `environment` - Ambiente de deploy (opcional, padrão: "dev")
///
/// # Returns
///
/// Um `Result` indicando sucesso ou erro na operação.
pub async fn run(
    dist: String,
    org_name: Option<String>,
    project_name: Option<String>,
    hash: Option<String>,
    bucket: Option<String>,
    s3_endpoint: Option<String>,
    environment: Option<String>,
) -> anyhow::Result<()> {
    // Coleta inputs do usuário
    let inputs = collect_sync_inputs(
        org_name,
        project_name,
        hash,
        bucket,
        s3_endpoint,
        environment,
    )?;

    let project_config = ProjectConfig::new(
        inputs.org_name.clone(),
        inputs.project_name.clone(),
    );

    print_project_info(&project_config);
    print_sync_info(&dist, &inputs);

    // Inicializa serviço S3
    let s3_service = S3Service::new(inputs.bucket.clone(), inputs.s3_endpoint.clone()).await?;

    // Lista arquivos para upload
    let dist_path = Path::new(&dist);
    let files = utils::list_files(dist_path)?;

    print_files_found(files.len());

    // Gera caminho S3 base
    let s3_base_path = project_config.s3_path(&inputs.environment, &inputs.hash);

    // Faz upload dos arquivos
    upload_files_to_s3(&s3_service, &files, dist_path, &s3_base_path).await?;

    print_sync_completion(&inputs.bucket, &s3_base_path);

    Ok(())
}

/// Estrutura para agrupar inputs coletados do usuário
struct SyncInputs {
    org_name: String,
    project_name: String,
    hash: String,
    bucket: String,
    s3_endpoint: Option<String>,
    environment: String,
}

/// Coleta todos os inputs necessários do usuário para sincronização.
///
/// # Arguments
///
/// * `org_name` - Nome da organização (opcional)
/// * `project_name` - Nome do projeto (opcional)
/// * `hash` - Hash para localizar arquivos (opcional)
/// * `bucket` - Nome do bucket S3 (opcional)
/// * `s3_endpoint` - Endpoint S3 customizado (opcional)
/// * `environment` - Ambiente de deploy (opcional)
///
/// # Returns
///
/// Um `Result` contendo `SyncInputs` com todos os valores coletados.
fn collect_sync_inputs(
    org_name: Option<String>,
    project_name: Option<String>,
    hash: Option<String>,
    bucket: Option<String>,
    s3_endpoint: Option<String>,
    environment: Option<String>,
) -> anyhow::Result<SyncInputs> {
    let org_name = org_name
        .or_else(|| Text::new("Nome da organização:").prompt().ok())
        .ok_or_else(|| anyhow::anyhow!("Nome da organização é obrigatório"))?;

    let project_name = project_name
        .or_else(|| Text::new("Nome do projeto:").prompt().ok())
        .ok_or_else(|| anyhow::anyhow!("Nome do projeto é obrigatório"))?;

    let hash = hash
        .or_else(|| Text::new("Hash para localizar arquivos:").prompt().ok())
        .ok_or_else(|| anyhow::anyhow!("Hash é obrigatório"))?;

    let bucket = bucket
        .or_else(|| Text::new("Nome do bucket S3:").prompt().ok())
        .ok_or_else(|| anyhow::anyhow!("Bucket é obrigatório"))?;

    let s3_endpoint = s3_endpoint.or_else(|| {
        Text::new("Endpoint S3 (deixe em branco para usar padrão AWS):")
            .with_help_message("Ex: https://s3.amazonaws.com")
            .prompt()
            .ok()
            .filter(|s| !s.is_empty())
    });

    let environment = environment
        .or_else(|| {
            Select::new("Ambiente:", ENVIRONMENTS.to_vec())
                .prompt()
                .ok()
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "dev".to_string());

    Ok(SyncInputs {
        org_name,
        project_name,
        hash,
        bucket,
        s3_endpoint,
        environment,
    })
}

/// Imprime informações do projeto.
///
/// # Arguments
///
/// * `project_config` - Configuração do projeto
fn print_project_info(project_config: &ProjectConfig) {
    println!(
        "{} {}",
        "📦 Projeto:".bright_white(),
        format!(
            "{}/{}",
            project_config.org_name, project_config.project_name
        )
        .bright_cyan()
    );
}

/// Imprime informações da sincronização.
///
/// # Arguments
///
/// * `dist` - Caminho da pasta dist
/// * `inputs` - Inputs coletados do usuário
fn print_sync_info(dist: &str, inputs: &SyncInputs) {
    println!("\n{}", "🔄 Iniciando sincronização...".bright_yellow());
    println!("  Dist: {}", dist.bright_white());
    println!("  Hash: {}", inputs.hash.bright_white());
    println!("  Bucket: {}", inputs.bucket.bright_white());
    println!("  Ambiente: {}", inputs.environment.bright_white());
}

/// Imprime a quantidade de arquivos encontrados.
///
/// # Arguments
///
/// * `file_count` - Número de arquivos encontrados
fn print_files_found(file_count: usize) {
    println!(
        "\n{} {} arquivos encontrados",
        "📁".bright_cyan(),
        file_count
    );
}

/// Faz upload de todos os arquivos para o S3.
///
/// # Arguments
///
/// * `s3_service` - Serviço S3 para fazer upload
/// * `files` - Lista de arquivos para upload
/// * `dist_path` - Caminho base da pasta dist
/// * `s3_base_path` - Caminho base no S3
///
/// # Returns
///
/// Um `Result` indicando sucesso ou erro no upload.
async fn upload_files_to_s3(
    s3_service: &S3Service,
    files: &[PathBuf],
    dist_path: &Path,
    s3_base_path: &str,
) -> anyhow::Result<()> {
    for (index, file_path) in files.iter().enumerate() {
        let relative_path = file_path.strip_prefix(dist_path)?;
        let s3_key = build_s3_key(s3_base_path, relative_path);

        utils::show_progress(
            index + 1,
            files.len(),
            &relative_path.display().to_string(),
        );

        s3_service.upload_file(file_path, &s3_key).await?;
    }

    Ok(())
}

/// Constrói a chave S3 para um arquivo.
///
/// Normaliza caminhos do Windows (substitui `\` por `/`).
///
/// # Arguments
///
/// * `s3_base_path` - Caminho base no S3
/// * `relative_path` - Caminho relativo do arquivo
///
/// # Returns
///
/// A chave S3 completa para o arquivo.
pub(crate) fn build_s3_key(s3_base_path: &str, relative_path: &Path) -> String {
    let s3_key = format!("{}/{}", s3_base_path, relative_path.display());
    // Normaliza caminhos do Windows
    s3_key.replace('\\', "/")
}

/// Imprime mensagem de conclusão da sincronização.
///
/// # Arguments
///
/// * `bucket` - Nome do bucket S3
/// * `s3_base_path` - Caminho base no S3 onde os arquivos foram enviados
fn print_sync_completion(bucket: &str, s3_base_path: &str) {
    println!("\n{} Sincronização concluída!", "✅".bright_green());
    println!(
        "{} Arquivos disponíveis em: {}",
        "📍".bright_cyan(),
        format!("s3://{}/{}", bucket, s3_base_path).bright_white()
    );
}

