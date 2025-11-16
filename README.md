# 🦀 GOF CLI - Rust

CLI tool para gerenciar microfrontends usando Single SPA, escrito em Rust.

Inspirado no [@gang-of-front/cli](https://github.com/gang-of-front/cli), este projeto é uma implementação em Rust com as mesmas funcionalidades.

## 🚀 Funcionalidades

* 🚀 **Gerenciamento de Microfrontends**: Deploy e sincronização de microfrontends para S3
* 📦 **Atualização de Import Map**: Atualiza automaticamente o import-map.json para aplicações Single SPA
* 🔄 **Suporte a Ambientes**: Deploy para diferentes ambientes (dev, stg, prod)
* ✅ **Verificação Remota**: Verifica arquivos remotos antes de atualizar import maps
* 🎯 **Prompts Interativos**: Interface CLI amigável com prompts interativos

## 📋 Pré-requisitos

### Instalar Rust

1. **No macOS/Linux:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **No Windows:**
   - Baixe e execute o instalador: https://rustup.rs/

3. **Verificar instalação:**
   ```bash
   rustc --version
   cargo --version
   ```

### Configurar Credenciais

O CLI precisa de credenciais configuradas para acessar o S3 ou serviços compatíveis (como Cloudflare R2).

#### Opção 1: AWS S3 (Credenciais AWS padrão)

```bash
# Usando AWS CLI
aws configure

# Ou variáveis de ambiente
export AWS_ACCESS_KEY_ID=your_access_key
export AWS_SECRET_ACCESS_KEY=your_secret_key
export AWS_REGION=us-east-1
```

**Nota:** Credenciais AWS padrão têm chaves de acesso com 20 caracteres.

#### Opção 2: Cloudflare R2 (Requer chaves de 32 caracteres)

Para usar o Cloudflare R2, você precisa gerar credenciais específicas do R2:

1. **Acesse o Dashboard do Cloudflare:**
   - Faça login em https://dash.cloudflare.com
   - Selecione sua conta

2. **Navegue até R2:**
   - No menu lateral, clique em **R2** (ou vá para **Workers & Pages** > **R2**)

3. **Crie um bucket (se ainda não tiver):**
   - Clique em **Create bucket**
   - Escolha um nome para o bucket
   - Selecione a localização

4. **Gere as credenciais de API:**
   - No dashboard do R2, clique em **Manage R2 API Tokens**
   - Ou acesse diretamente: https://dash.cloudflare.com/?to=/:account/r2/api-tokens
   - Clique em **Create API token**
   - Configure o token:
     - **Token name:** Dê um nome descritivo (ex: "CLI Development")
     - **Permissions:** Selecione **Object Read & Write** ou **Admin Read & Write**
     - **TTL:** Opcional - deixe em branco para não expirar, ou defina uma data
     - **Buckets:** Selecione o bucket específico ou **All buckets**
   - Clique em **Create API Token**

5. **Copie as credenciais:**
   - **Access Key ID:** Chave de acesso com 32 caracteres (ex: `a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6`)
   - **Secret Access Key:** Chave secreta (será mostrada apenas uma vez - copie imediatamente!)

6. **Configure as variáveis de ambiente:**
   ```bash
   export AWS_ACCESS_KEY_ID="sua-access-key-id-r2-de-32-caracteres"
   export AWS_SECRET_ACCESS_KEY="seu-secret-access-key-r2"
   ```

7. **Use o endpoint do R2:**
   - Ao executar os comandos, use o parâmetro `--s3-endpoint` com o endpoint do seu R2
   - Formato: `https://<account-id>.r2.cloudflarestorage.com`
   - Você pode encontrar seu Account ID no dashboard do Cloudflare (canto superior direito)

**Exemplo de uso com R2:**
```bash
cargo run -- microfrontends-sync \
  --bucket meu-bucket-r2 \
  --s3-endpoint https://abc123def456.r2.cloudflarestorage.com \
  --org-name myorg \
  --project-name myproject \
  --hash abc123
```

**⚠️ Importante:**
- Credenciais R2 têm chaves de acesso com **32 caracteres** (diferente das AWS que têm 20)
- Se você receber o erro "Credential access key has length 20", significa que está usando credenciais AWS com R2
- Sempre use credenciais R2 quando usar o endpoint do Cloudflare R2

## 🛠️ Instalação

### Instalação Global (Recomendado)

```bash
# Clonar o repositório
git clone <repo-url>
cd rust-learning

# Compilar e instalar globalmente
make install

# Agora você pode usar o CLI de qualquer lugar:
gof-cli-rust --help
```

O comando `make install` irá:
1. Compilar o projeto em modo release (otimizado)
2. Instalar o binário em `~/.cargo/bin/` ou `~/.local/bin/`
3. Tornar o comando disponível globalmente no seu PATH

### Desenvolvimento Local

```bash
# Clonar o repositório
git clone <repo-url>
cd rust-learning

# Executar diretamente (sem instalar)
cargo run -- microfrontends-sync

# Ou compilar e usar localmente
make release
./target/release/gof-cli-rust microfrontends-sync
```

## 📖 Uso

### Comandos Disponíveis

#### `microfrontends-sync`

Sincroniza os arquivos do microfrontend compilado para o S3.

**Modo interativo:**
```bash
cargo run -- microfrontends-sync
```

**Com parâmetros:**
```bash
cargo run -- microfrontends-sync \
  --dist ./dist \
  --org-name myorg \
  --project-name myproject \
  --hash abc123 \
  --bucket my-bucket \
  --s3-endpoint https://s3.amazonaws.com \
  --environment prod
```

**Parâmetros:**
* `--dist` - Caminho da pasta dist (padrão: `./dist`)
* `--org-name` - Nome da organização (obrigatório, será solicitado se não fornecido)
* `--project-name` - Nome do projeto (obrigatório, será solicitado se não fornecido)
* `--hash` - Hash para localizar arquivos (obrigatório, será solicitado se não fornecido)
* `--bucket` - Nome do bucket S3 (obrigatório, será solicitado se não fornecido)
* `--s3-endpoint` - URL do endpoint S3 (opcional)
* `--environment` - Ambiente para deploy (`dev`, `stg`, ou `prod`, será solicitado se não fornecido)

**O que faz:**
* Faz upload dos arquivos da pasta `dist` para o S3
* Organiza arquivos no caminho: `microfrontends/{environment}/{orgName}/{projectName}/{hash}/`
* Mostra progresso de upload

#### `microfrontends-import-map`

Atualiza o arquivo import-map.json no S3 para registrar seu microfrontend.

**Modo interativo:**
```bash
cargo run -- microfrontends-import-map
```

**Com parâmetros:**
```bash
cargo run -- microfrontends-import-map \
  --org-name myorg \
  --project-name myproject \
  --hash abc123 \
  --bucket my-bucket \
  --s3-endpoint https://s3.amazonaws.com \
  --domain-bucket https://assets.gangoffront.com \
  --environment prod \
  --remote-verify true
```

**Parâmetros:**
* `--org-name` - Nome da organização (obrigatório, será solicitado se não fornecido)
* `--project-name` - Nome do projeto (obrigatório, será solicitado se não fornecido)
* `--hash` - Hash para localizar arquivos (obrigatório, será solicitado se não fornecido)
* `--bucket` - Nome do bucket S3 (obrigatório, será solicitado se não fornecido)
* `--s3-endpoint` - URL do endpoint S3 (opcional)
* `--domain-bucket` - Domínio público do bucket (padrão: `https://assets.gangoffront.com`)
* `--remote-verify` - Habilitar verificação de arquivo remoto (padrão: `true`)
* `--environment` - Ambiente para atualizar (`dev`, `stg`, ou `prod`, será solicitado se não fornecido)

**O que faz:**
* Baixa o import-map.json atual do S3
* Adiciona ou atualiza a entrada do seu microfrontend
* Mostra um diff das mudanças antes de fazer upload
* Faz upload do import-map.json atualizado de volta para o S3
* Verifica se o arquivo remoto existe (se `remote-verify` estiver habilitado)

## 🔧 Como Funciona

O CLI solicita as informações do projeto do usuário:

* **Nome da organização**: Fornecido via parâmetro `--org-name` ou prompt interativo
* **Nome do projeto**: Fornecido via parâmetro `--project-name` ou prompt interativo

O CLI usa essas informações para:

1. Determinar a estrutura de caminho S3 correta
2. Gerar a URL do serviço correta para import maps
3. Organizar arquivos em uma estrutura consistente

## 📁 Estrutura do Projeto

```
gof-cli-rust/
├── src/
│   ├── main.rs              # Ponto de entrada do CLI
│   ├── config.rs            # Leitura de configuração (Cargo.toml)
│   ├── s3.rs                # Operações S3
│   ├── utils.rs             # Funções utilitárias
│   └── commands/            # Comandos do CLI
│       ├── mod.rs
│       ├── sync.rs          # Comando microfrontends-sync
│       └── import_map.rs    # Comando microfrontends-import-map
├── Cargo.toml               # Dependências e configuração
└── README.md
```

## 🔄 Live Reload (Desenvolvimento)

Para ter recompilação automática durante o desenvolvimento:

### Opção 1: Usando Make (Recomendado)
```bash
make watch
```

### Opção 2: Usando o script
```bash
./dev.sh
```

### Opção 3: Manualmente
```bash
# Instalar cargo-watch
cargo install cargo-watch
# ou
make install-watch

# Executar com live reload
cargo watch -c -x run
```

## 🛠️ Comandos Make Úteis

O projeto inclui um `Makefile` completo com vários comandos úteis:

```bash
# Ver todos os comandos disponíveis
make help

# Desenvolvimento
make run              # Executar o projeto
make watch            # Executar com live reload
make check            # Verificar código
make test             # Executar testes

# Build
make build            # Compilar em modo debug
make release          # Compilar em modo release (otimizado)
make install          # Instalar binário globalmente

# Qualidade de código
make fmt              # Formatar código
make clippy           # Executar linter
make lint             # Executar todas as verificações
make pre-commit       # Checks antes de commit

# Comandos do CLI
make sync             # Executar microfrontends-sync (interativo)
make import-map       # Executar microfrontends-import-map (interativo)
make sync-help        # Ajuda do comando sync
make import-map-help  # Ajuda do comando import-map

# Utilitários
make clean            # Limpar arquivos compilados
make info             # Mostrar informações do projeto
```

## 📦 Dependências Principais

* **clap** - Parsing de argumentos CLI
* **inquire** - Prompts interativos
* **aws-sdk-s3** - Cliente AWS S3
* **serde/serde_json** - Serialização JSON
* **tokio** - Runtime assíncrono
* **anyhow** - Error handling
* **colored** - Cores no terminal

## 🧪 Testes

```bash
# Executar todos os testes
cargo test

# Executar testes com output
cargo test -- --nocapture
```

## 📚 Recursos de Aprendizado Rust

* **The Rust Book:** https://doc.rust-lang.org/book/
* **Rustlings:** https://rustlings.cool/
* **Rust by Example:** https://doc.rust-lang.org/rust-by-example/
* **Rust Playground:** https://play.rust-lang.org/

## 💡 Dicas

- Use `cargo check` para verificar erros sem compilar
- Use `cargo fmt` para formatar o código
- Use `cargo clippy` para melhorar a qualidade do código
- Sempre leia as mensagens de erro - elas são muito úteis!

## 📝 Licença

MIT

## 🤝 Contribuindo

Contribuições são bem-vindas! Sinta-se à vontade para abrir uma Pull Request.

---

Boa sorte na sua jornada com Rust! 🦀
