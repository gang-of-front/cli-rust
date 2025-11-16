use crate::config::ProjectConfig;
use crate::s3::S3Service;
use crate::utils;
use colored::*;
use convert_case::{Case, Casing};
use inquire::{Confirm, Select, Text};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

#[cfg(test)]
mod import_map_test;

const ENVIRONMENTS: &[&str] = &["dev", "stg", "prod"];
const IMPORT_MAP_KEY: &str = "import-map.json";

pub async fn run(
    org_name: Option<String>,
    project_name: Option<String>,
    hash: Option<String>,
    bucket: Option<String>,
    s3_endpoint: Option<String>,
    domain_bucket: String,
    remote_verify: bool,
    environment: Option<String>,
) -> anyhow::Result<()> {
    // Coleta inputs do usuário
    let inputs = collect_inputs(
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
    print_operation_info(&inputs, &domain_bucket);

    // Inicializa serviço S3
    let s3_service =
        S3Service::new(inputs.bucket.clone(), inputs.s3_endpoint.clone())
            .await?;

    // Gera URL do arquivo de entrada
    let entry_file_url = build_entry_file_url(
        &project_config,
        &domain_bucket,
        &inputs.environment,
        &inputs.hash,
        &inputs.org_name,
        &inputs.project_name,
    )?;

    // Verifica arquivo remoto se solicitado
    if remote_verify {
        verify_remote_file(&entry_file_url).await?;
    }

    // Baixa ou cria import-map
    let mut import_map = load_or_create_import_map(&s3_service).await?;

    // Atualiza import-map com nova entrada
    let old_value =
        update_import_map(&mut import_map, &project_config, &entry_file_url);

    // Mostra diff das mudanças
    show_import_map_diff(&project_config, old_value, &entry_file_url);

    // Confirma e faz upload
    if confirm_upload()? {
        upload_import_map(&s3_service, &import_map, &inputs.bucket).await?;
    } else {
        println!("{} Operação cancelada", "❌".bright_red());
    }

    Ok(())
}

// Estrutura para agrupar inputs coletados
struct UserInputs {
    org_name: String,
    project_name: String,
    hash: String,
    bucket: String,
    s3_endpoint: Option<String>,
    environment: String,
}

/// Coleta todos os inputs necessários do usuário
fn collect_inputs(
    org_name: Option<String>,
    project_name: Option<String>,
    hash: Option<String>,
    bucket: Option<String>,
    s3_endpoint: Option<String>,
    environment: Option<String>,
) -> anyhow::Result<UserInputs> {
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

    Ok(UserInputs {
        org_name,
        project_name,
        hash,
        bucket,
        s3_endpoint,
        environment,
    })
}

/// Imprime informações do projeto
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

/// Imprime informações da operação
fn print_operation_info(inputs: &UserInputs, domain_bucket: &str) {
    println!("\n{}", "🔄 Atualizando import-map...".bright_yellow());
    println!("  Hash: {}", inputs.hash.bright_white());
    println!("  Bucket: {}", inputs.bucket.bright_white());
    println!("  Ambiente: {}", inputs.environment.bright_white());
    println!("  Domain: {}", domain_bucket.bright_white());
}

/// Normaliza uma string para kebab-case usando a biblioteca `convert_case`.
///
/// Converte diferentes formatos de nomenclatura (CamelCase, snake_case, etc.) e
/// caracteres especiais para kebab-case padronizado.
///
/// # Comportamento
///
/// - Remove o símbolo `@` no início da string (comportamento específico do nosso caso de uso)
/// - Substitui caracteres especiais por espaços antes da conversão
/// - Remove hífens duplicados e do início/fim
///
/// # Arguments
///
/// * `input` - A string a ser normalizada
///
/// # Returns
///
/// Uma nova `String` em kebab-case.
///
/// # Examples
///
/// ```
/// use gof_cli_rust::commands::import_map::normalize_to_kebab_case;
///
/// assert_eq!(normalize_to_kebab_case("myProject"), "my-project");
/// assert_eq!(normalize_to_kebab_case("my_project"), "my-project");
/// assert_eq!(normalize_to_kebab_case("my project"), "my-project");
/// assert_eq!(normalize_to_kebab_case("my@project"), "my-project");
/// assert_eq!(normalize_to_kebab_case("@myorg"), "myorg");
/// ```
///
/// Conversões comuns:
/// - `"myProject"` → `"my-project"`
/// - `"my_project"` → `"my-project"`
/// - `"my project"` → `"my-project"`
/// - `"my@project"` → `"my-project"`
/// - `"@myorg"` → `"myorg"`
pub fn normalize_to_kebab_case(input: &str) -> String {
    // Remove @ no início (comportamento específico do nosso caso de uso)
    let input_clean = input.trim_start_matches('@');
    
    if input_clean.is_empty() {
        return String::new();
    }

    // Pré-processa: substitui caracteres especiais por espaços
    // (a biblioteca convert_case trata espaços e underscores como separadores)
    let preprocessed: String = input_clean
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c.is_whitespace() {
                c
            } else {
                // Substitui caracteres especiais por espaço
                ' '
            }
        })
        .collect();

    // Usa a biblioteca convert_case para fazer a conversão
    let result = preprocessed.to_case(Case::Kebab);
    
    // Remove hífens duplicados e do início/fim (caso a biblioteca tenha deixado)
    result
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Constrói a URL do arquivo de entrada do microfrontend.
///
/// Gera a URL completa para o arquivo JavaScript de entrada do microfrontend,
/// normalizando os nomes da organização e projeto para kebab-case antes de
/// construir o nome do arquivo.
///
/// # Arguments
///
/// * `project_config` - Configuração do projeto contendo org_name e project_name
/// * `domain_bucket` - Domínio público do bucket S3 (ex: "https://assets.example.com")
/// * `environment` - Ambiente de deploy ("dev", "stg", ou "prod")
/// * `hash` - Hash para localizar os arquivos na versão específica
/// * `org_name` - Nome da organização (será normalizado para kebab-case)
/// * `project_name` - Nome do projeto (será normalizado para kebab-case)
///
/// # Returns
///
/// Uma `Result` contendo a URL completa do arquivo de entrada, ou um erro se
/// houver problema na construção.
///
/// # Examples
///
/// ```
/// use gof_cli_rust::config::ProjectConfig;
/// use gof_cli_rust::commands::import_map::build_entry_file_url;
/// # let config = ProjectConfig::new("myorg".to_string(), "myproject".to_string());
/// # let url = build_entry_file_url(
/// #     &config,
/// #     "https://assets.example.com",
/// #     "prod",
/// #     "abc123",
/// #     "myorg",
/// #     "myproject",
/// # ).unwrap();
/// # assert!(url.contains("myorg-myproject.js"));
/// ```
pub fn build_entry_file_url(
    project_config: &ProjectConfig,
    domain_bucket: &str,
    environment: &str,
    hash: &str,
    org_name: &str,
    project_name: &str,
) -> anyhow::Result<String> {
    let service_url =
        project_config.service_url(domain_bucket, environment, hash);

    // Normaliza os nomes para kebab-case
    let org_name_normalized = normalize_to_kebab_case(org_name);
    let project_name_normalized = normalize_to_kebab_case(project_name);

    // Constrói o nome do arquivo: org-project-name.js
    let entry_file = format!("{}-{}.js", org_name_normalized, project_name_normalized);
    let entry_file_url = format!("{}/{}", service_url, entry_file);

    Ok(entry_file_url)
}

/// Verifica se o arquivo remoto existe
async fn verify_remote_file(entry_file_url: &str) -> anyhow::Result<()> {
    println!("\n{} Verificando arquivo remoto...", "🔍".bright_cyan());
    let exists = utils::verify_remote_file(entry_file_url).await?;

    if !exists {
        println!(
            "{} Arquivo não encontrado: {}",
            "⚠️".bright_yellow(),
            entry_file_url.bright_white()
        );

        let proceed = Confirm::new("Deseja continuar mesmo assim?")
            .with_default(false)
            .prompt()?;

        if !proceed {
            println!("{} Operação cancelada", "❌".bright_red());
            anyhow::bail!("Operação cancelada pelo usuário");
        }
    } else {
        println!("{} Arquivo verificado com sucesso!", "✅".bright_green());
    }

    Ok(())
}

/// Extrai os imports de um JSON de import-map.
///
/// Parseia um objeto JSON de import-map e retorna um `HashMap` contendo
/// os mapeamentos de serviços para suas URLs.
///
/// # Arguments
///
/// * `import_map_json` - O valor JSON do import-map (deve ter uma chave "imports")
///
/// # Returns
///
/// Um `HashMap` onde as chaves são os nomes dos serviços (ex: "org/project")
/// e os valores são as URLs dos arquivos JavaScript.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use gof_cli_rust::commands::import_map::parse_import_map_json;
/// # let json = json!({
/// #     "imports": {
/// #         "myorg/myproject": "https://example.com/file.js"
/// #     }
/// # });
/// # let imports = parse_import_map_json(&json);
/// # assert_eq!(imports.len(), 1);
/// # assert_eq!(imports.get("myorg/myproject").unwrap().as_str().unwrap(), "https://example.com/file.js");
/// ```
pub fn parse_import_map_json(
    import_map_json: &Value,
) -> HashMap<String, Value> {
    import_map_json
        .get("imports")
        .and_then(|v| v.as_object())
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<String, Value>>()
        })
        .unwrap_or_default()
}

/// Carrega o import-map existente ou cria um novo
async fn load_or_create_import_map(
    s3_service: &S3Service,
) -> anyhow::Result<HashMap<String, Value>> {
    println!("\n{} Baixando import-map atual...", "📥".bright_cyan());

    let import_map_json = if s3_service.file_exists(IMPORT_MAP_KEY).await {
        let data = s3_service.download_file(IMPORT_MAP_KEY).await?;
        let content = String::from_utf8(data)?;
        serde_json::from_str::<Value>(&content)?
    } else {
        println!(
            "{} Import-map não encontrado, criando novo...",
            "🆕".bright_yellow()
        );
        json!({
            "imports": {}
        })
    };

    // Extrai imports do JSON usando a função de parsing
    let imports = parse_import_map_json(&import_map_json);

    Ok(imports)
}

/// Atualiza o import-map com uma nova entrada.
///
/// Adiciona ou atualiza uma entrada no HashMap de imports usando o formato
/// `org_name/project_name` como chave.
///
/// # Arguments
///
/// * `imports` - HashMap mutável de imports a ser atualizado
/// * `project_config` - Configuração do projeto (org_name e project_name)
/// * `entry_file_url` - URL do arquivo JavaScript de entrada
///
/// # Returns
///
/// Um `Option<Value>` contendo o valor anterior se a entrada já existia,
/// ou `None` se for uma nova entrada.
///
/// # Examples
///
/// ```
/// use std::collections::HashMap;
/// use gof_cli_rust::config::ProjectConfig;
/// use gof_cli_rust::commands::import_map::update_import_map;
/// # let mut imports = HashMap::new();
/// # let config = ProjectConfig::new("myorg".to_string(), "myproject".to_string());
/// # let old = update_import_map(&mut imports, &config, "https://example.com/file.js");
/// # assert!(old.is_none()); // Nova entrada
/// # assert_eq!(imports.get("myorg/myproject").unwrap().as_str().unwrap(), "https://example.com/file.js");
/// ```
pub fn update_import_map(
    imports: &mut HashMap<String, Value>,
    project_config: &ProjectConfig,
    entry_file_url: &str,
) -> Option<Value> {
    let service_name = format!(
        "{}/{}",
        project_config.org_name, project_config.project_name
    );
    let old_value = imports.get(&service_name).cloned();
    imports.insert(service_name, json!(entry_file_url));
    old_value
}

/// Mostra o diff das mudanças no import-map de forma visual.
///
/// Exibe as mudanças que serão aplicadas ao import-map, diferenciando entre
/// atualizações de entradas existentes e novas entradas. A saída é formatada
/// com cores para facilitar a visualização:
/// - 🔄 (amarelo) para atualizações
/// - ➕ (verde) para novas entradas
/// - Valores antigos em vermelho
/// - Valores novos em verde
///
/// # Arguments
///
/// * `project_config` - Configuração do projeto contendo org_name e project_name
/// * `old_value` - Valor anterior da entrada no import-map, ou `None` se for uma nova entrada
/// * `entry_file_url` - Nova URL do arquivo JavaScript de entrada
///
/// # Examples
///
/// ```
/// use gof_cli_rust::config::ProjectConfig;
/// use serde_json::json;
/// use gof_cli_rust::commands::import_map::show_import_map_diff;
/// # let config = ProjectConfig::new("myorg".to_string(), "myproject".to_string());
/// # // Nova entrada (old_value é None)
/// # show_import_map_diff(&config, None, "https://example.com/new.js");
/// # // Output: ➕ myorg/myproject: null → https://example.com/new.js
/// #
/// # // Atualização (old_value existe)
/// # show_import_map_diff(&config, Some(json!("https://example.com/old.js")), "https://example.com/new.js");
/// # // Output: 🔄 myorg/myproject: https://example.com/old.js → https://example.com/new.js
/// ```
pub fn show_import_map_diff(
    project_config: &ProjectConfig,
    old_value: Option<Value>,
    entry_file_url: &str,
) {
    let service_name = format!(
        "{}/{}",
        project_config.org_name, project_config.project_name
    );

    println!("\n{} Mudanças no import-map:", "📝".bright_cyan());
    if let Some(old) = old_value {
        println!(
            "  {} {}: {} → {}",
            "🔄".bright_yellow(),
            service_name.bright_white(),
            old.as_str().unwrap_or("null").bright_red(),
            entry_file_url.bright_green()
        );
    } else {
        println!(
            "  {} {}: {} → {}",
            "➕".bright_green(),
            service_name.bright_white(),
            "null".bright_red(),
            entry_file_url.bright_green()
        );
    }
}

/// Solicita confirmação do usuário antes de fazer upload
fn confirm_upload() -> anyhow::Result<bool> {
    Ok(
        Confirm::new("Deseja fazer upload do import-map atualizado?")
            .with_default(true)
            .prompt()?,
    )
}

/// Constrói o JSON do import-map a partir dos imports.
///
/// Cria um objeto JSON válido no formato de import-map do Single SPA,
/// contendo a chave "imports" com os mapeamentos de serviços.
///
/// # Arguments
///
/// * `imports` - HashMap contendo os mapeamentos de serviços para URLs
///
/// # Returns
///
/// Um `Value` JSON no formato `{ "imports": { ... } }`
///
/// # Examples
///
/// ```
/// use std::collections::HashMap;
/// use serde_json::{json, Value};
/// use gof_cli_rust::commands::import_map::build_import_map_json;
/// # let mut imports = HashMap::new();
/// # imports.insert("myorg/myproject".to_string(), json!("https://example.com/file.js"));
/// # let json = build_import_map_json(&imports);
/// # assert!(json.get("imports").is_some());
/// ```
pub fn build_import_map_json(
    imports: &HashMap<String, Value>,
) -> Value {
    let mut new_import_map = Map::new();
    new_import_map.insert("imports".to_string(), json!(imports));
    Value::Object(new_import_map)
}

/// Faz upload do import-map atualizado para o S3
async fn upload_import_map(
    s3_service: &S3Service,
    imports: &HashMap<String, Value>,
    bucket: &str,
) -> anyhow::Result<()> {
    // Cria novo JSON com imports atualizados usando a função de construção
    let new_json = build_import_map_json(imports);

    // Faz upload do import-map atualizado
    println!("\n{} Fazendo upload do import-map...", "📤".bright_cyan());
    let json_string = serde_json::to_string_pretty(&new_json)?;
    s3_service
        .upload_string(&json_string, IMPORT_MAP_KEY)
        .await?;

    println!(
        "\n{} Import-map atualizado com sucesso!",
        "✅".bright_green()
    );
    println!(
        "{} Localização: s3://{}/{}",
        "📍".bright_cyan(),
        bucket,
        IMPORT_MAP_KEY
    );

    Ok(())
}
