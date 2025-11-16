#[cfg(test)]
mod config_test;

#[derive(Debug, Clone)]
pub struct ProjectConfig {
    pub org_name: String,
    pub project_name: String,
}

impl ProjectConfig {
    /// Cria uma nova configuração do projeto com org_name e project_name fornecidos
    pub fn new(org_name: String, project_name: String) -> Self {
        Self {
            org_name,
            project_name,
        }
    }

    /// Gera o caminho S3 para os arquivos do microfrontend
    ///
    /// Normaliza os nomes da organização e projeto removendo o prefixo `@` e
    /// convertendo para kebab-case para garantir um caminho válido no S3.
    pub fn s3_path(&self, environment: &str, hash: &str) -> String {
        use crate::commands::import_map::normalize_to_kebab_case;
        
        let org_name_normalized = normalize_to_kebab_case(&self.org_name);
        let project_name_normalized = normalize_to_kebab_case(&self.project_name);
        
        format!(
            "microfrontends/{}/{}/{}/{}",
            environment, org_name_normalized, project_name_normalized, hash
        )
    }

    /// Gera a URL do serviço para o import-map
    pub fn service_url(
        &self,
        domain_bucket: &str,
        environment: &str,
        hash: &str,
    ) -> String {
        let path = self.s3_path(environment, hash);
        format!("{}/{}", domain_bucket.trim_end_matches('/'), path)
    }
}
