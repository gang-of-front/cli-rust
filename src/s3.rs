use aws_config::BehaviorVersion;
use aws_sdk_s3::Client as S3Client;
use aws_sdk_s3::config::Credentials;
use std::path::Path;

pub struct S3Service {
    client: S3Client,
    bucket: String,
}

impl S3Service {
    /// Cria um novo serviço S3
    ///
    /// # Credenciais
    ///
    /// As credenciais são carregadas automaticamente do ambiente usando a seguinte ordem:
    /// 1. Variáveis de ambiente `AWS_ACCESS_KEY_ID` e `AWS_SECRET_ACCESS_KEY`
    /// 2. Arquivo de credenciais AWS (`~/.aws/credentials`)
    /// 3. IAM roles (se executando em EC2/ECS/Lambda)
    ///
    /// # Nota sobre comprimento de chaves de acesso
    ///
    /// - **AWS S3 padrão**: Chaves de acesso têm 20 caracteres
    /// - **Cloudflare R2 e outros serviços compatíveis**: Requerem chaves de 32 caracteres
    ///
    /// Se você receber o erro "Credential access key has length 20", significa que:
    /// - Você está usando credenciais AWS (20 caracteres) com um serviço que requer 32 caracteres
    /// - **Solução**: Use credenciais específicas do serviço (ex: credenciais R2 do Cloudflare)
    ///
    /// # Arguments
    ///
    /// * `bucket` - Nome do bucket S3
    /// * `endpoint` - Endpoint customizado (opcional, ex: "https://<account-id>.r2.cloudflarestorage.com" para R2)
    ///
    /// # Errors
    ///
    /// Retorna erro se houver problema ao carregar credenciais ou configurar o cliente.
    pub async fn new(
        bucket: String,
        endpoint: Option<String>,
    ) -> anyhow::Result<Self> {
        let mut config_builder = aws_config::defaults(BehaviorVersion::latest());

        // Permite configurar credenciais manualmente via variáveis de ambiente
        // Isso é útil para serviços compatíveis com S3 que requerem chaves de 32 caracteres
        // (como Cloudflare R2) quando você tem chaves AWS padrão de 20 caracteres
        if let (Ok(access_key_id), Ok(secret_access_key)) = (
            std::env::var("AWS_ACCESS_KEY_ID"),
            std::env::var("AWS_SECRET_ACCESS_KEY"),
        ) {
            // Valida o comprimento da chave de acesso e fornece mensagem de erro útil
            if access_key_id.len() == 20 && endpoint.is_some() {
                eprintln!(
                    "{} Aviso: Você está usando uma chave de acesso com 20 caracteres (formato AWS padrão) com um endpoint customizado.",
                    "⚠️"
                );
                eprintln!(
                    "   Alguns serviços compatíveis com S3 (como Cloudflare R2) requerem chaves de 32 caracteres."
                );
                eprintln!(
                    "   Se você receber erros de autenticação, verifique se está usando as credenciais corretas para o serviço."
                );
            }

            // Cria credenciais manualmente
            let credentials = Credentials::new(
                &access_key_id,
                &secret_access_key,
                std::env::var("AWS_SESSION_TOKEN").ok(),
                None, // expiration
                "manual", // provider_name
            );
            config_builder = config_builder.credentials_provider(credentials);
        }

        let mut config = config_builder.load().await;

        // Se um endpoint customizado foi fornecido, configure-o
        if let Some(endpoint_url) = &endpoint {
            config = config.to_builder().endpoint_url(endpoint_url).build();
        }

        let client = S3Client::new(&config);

        Ok(S3Service { client, bucket })
    }

    /// Faz upload de um arquivo para S3
    pub async fn upload_file(
        &self,
        local_path: &Path,
        s3_key: &str,
    ) -> anyhow::Result<()> {
        let body =
            aws_sdk_s3::primitives::ByteStream::from_path(local_path).await?;

        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(s3_key)
            .body(body)
            .send()
            .await?;

        Ok(())
    }

    /// Baixa um arquivo do S3
    pub async fn download_file(&self, s3_key: &str) -> anyhow::Result<Vec<u8>> {
        let response = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(s3_key)
            .send()
            .await?;

        let data = response.body.collect().await?.into_bytes();
        Ok(data.to_vec())
    }

    /// Faz upload de um arquivo como string (JSON, etc)
    pub async fn upload_string(
        &self,
        content: &str,
        s3_key: &str,
    ) -> anyhow::Result<()> {
        let body = aws_sdk_s3::primitives::ByteStream::from(
            content.as_bytes().to_vec(),
        );

        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(s3_key)
            .body(body)
            .send()
            .await?;

        Ok(())
    }

    /// Verifica se um arquivo existe no S3
    pub async fn file_exists(&self, s3_key: &str) -> bool {
        self.client
            .head_object()
            .bucket(&self.bucket)
            .key(s3_key)
            .send()
            .await
            .is_ok()
    }
}
