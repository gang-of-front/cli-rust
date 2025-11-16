# Makefile para o GOF CLI - Rust
# CLI tool para gerenciar microfrontends usando Single SPA

.PHONY: help run build release install clean test fmt clippy check watch watch-check watch-test
.PHONY: sync import-map sync-help import-map-help install-watch

# Variáveis
BINARY_NAME = gof-cli-rust
RELEASE_BINARY = target/release/$(BINARY_NAME)
DEBUG_BINARY = target/debug/$(BINARY_NAME)

# Comando padrão
.DEFAULT_GOAL := help

##@ Desenvolvimento

# Executar o projeto (modo debug)
run:
	@echo "🚀 Executando CLI em modo debug..."
	cargo run

# Executar com live reload (requer cargo-watch instalado)
watch:
	@echo "🔄 Executando com live reload..."
	cargo watch -c -x run

# Verificar código sem compilar
check:
	@echo "🔍 Verificando código..."
	cargo check

# Verificar código com live reload
watch-check:
	@echo "🔄 Verificando código com live reload..."
	cargo watch -x check

# Executar testes
test:
	@echo "🧪 Executando testes..."
	cargo test

# Executar testes com output detalhado
test-verbose:
	@echo "🧪 Executando testes com output detalhado..."
	cargo test -- --nocapture

# Executar testes com live reload
watch-test:
	@echo "🔄 Executando testes com live reload..."
	cargo watch -x test

##@ Build

# Compilar em modo debug
build:
	@echo "🔨 Compilando em modo debug..."
	cargo build

# Compilar em modo release (otimizado)
release:
	@echo "🔨 Compilando em modo release (otimizado)..."
	cargo build --release
	@echo "✅ Binário disponível em: $(RELEASE_BINARY)"

# Instalar o binário globalmente (em ~/.cargo/bin)
install: release
	@echo "📦 Instalando binário globalmente..."
	cp $(RELEASE_BINARY) ~/.cargo/bin/$(BINARY_NAME) || \
	cp $(RELEASE_BINARY) ~/.local/bin/$(BINARY_NAME) || \
	(echo "⚠️  Não foi possível instalar. Tente manualmente:" && \
	 echo "   cp $(RELEASE_BINARY) /usr/local/bin/$(BINARY_NAME)")
	@echo "✅ Instalado! Use '$(BINARY_NAME)' para executar."

##@ Qualidade de Código

# Formatar código
fmt:
	@echo "✨ Formatando código..."
	cargo fmt

# Verificar formatação
fmt-check:
	@echo "🔍 Verificando formatação..."
	cargo fmt -- --check

# Executar linter
clippy:
	@echo "🔍 Executando clippy..."
	cargo clippy -- -D warnings

# Executar todas as verificações (check + fmt + clippy)
lint: fmt-check clippy
	@echo "✅ Todas as verificações passaram!"

##@ Comandos do CLI

# Executar microfrontends-sync (modo interativo)
sync:
	@echo "🚀 Executando microfrontends-sync..."
	cargo run -- microfrontends-sync

# Executar microfrontends-import-map (modo interativo)
import-map:
	@echo "📦 Executando microfrontends-import-map..."
	cargo run -- microfrontends-import-map

# Mostrar ajuda do comando sync
sync-help:
	@cargo run -- microfrontends-sync --help

# Mostrar ajuda do comando import-map
import-map-help:
	@cargo run -- microfrontends-import-map --help

# Mostrar ajuda geral do CLI
cli-help:
	@cargo run -- --help

##@ Utilitários

# Limpar arquivos compilados
clean:
	@echo "🧹 Limpando arquivos compilados..."
	cargo clean
	@echo "✅ Limpeza concluída!"

# Instalar cargo-watch (ferramenta de desenvolvimento)
install-watch:
	@echo "📦 Instalando cargo-watch..."
	cargo install cargo-watch
	@echo "✅ cargo-watch instalado!"

# Mostrar informações do projeto
info:
	@echo "📋 Informações do Projeto:"
	@echo "  Nome: $(BINARY_NAME)"
	@echo "  Versão: $$(grep '^version' Cargo.toml | cut -d '"' -f 2)"
	@echo "  Rust: $$(rustc --version)"
	@echo "  Cargo: $$(cargo --version)"
	@echo ""
	@echo "📁 Binários:"
	@echo "  Debug: $(DEBUG_BINARY)"
	@echo "  Release: $(RELEASE_BINARY)"

# Executar todos os checks antes de commit
pre-commit: fmt-check clippy test
	@echo "✅ Todos os checks passaram! Pronto para commit."

##@ Ajuda

# Mostrar ajuda
help: ## Mostrar esta mensagem de ajuda
	@echo "🦀 GOF CLI - Makefile"
	@echo ""
	@echo "Uso: make [comando]"
	@echo ""
	@echo "Comandos disponíveis:"
	@echo ""
	@echo "📦 Desenvolvimento:"
	@echo "  make run           - Executar o projeto (debug)"
	@echo "  make watch         - Executar com live reload"
	@echo "  make check         - Verificar código sem compilar"
	@echo "  make watch-check   - Verificar código com live reload"
	@echo "  make test          - Executar testes"
	@echo "  make test-verbose  - Executar testes com output detalhado"
	@echo "  make watch-test    - Executar testes com live reload"
	@echo ""
	@echo "🔨 Build:"
	@echo "  make build         - Compilar em modo debug"
	@echo "  make release       - Compilar em modo release (otimizado)"
	@echo "  make install       - Instalar binário globalmente"
	@echo ""
	@echo "✨ Qualidade de Código:"
	@echo "  make fmt           - Formatar código"
	@echo "  make fmt-check     - Verificar formatação"
	@echo "  make clippy        - Executar linter"
	@echo "  make lint          - Executar todas as verificações"
	@echo "  make pre-commit    - Executar checks antes de commit"
	@echo ""
	@echo "🚀 Comandos do CLI:"
	@echo "  make sync          - Executar microfrontends-sync (interativo)"
	@echo "  make import-map    - Executar microfrontends-import-map (interativo)"
	@echo "  make sync-help     - Mostrar ajuda do comando sync"
	@echo "  make import-map-help - Mostrar ajuda do comando import-map"
	@echo "  make cli-help      - Mostrar ajuda geral do CLI"
	@echo ""
	@echo "🛠️  Utilitários:"
	@echo "  make clean         - Limpar arquivos compilados"
	@echo "  make install-watch - Instalar cargo-watch"
	@echo "  make info          - Mostrar informações do projeto"
	@echo "  make help          - Mostrar esta ajuda"
	@echo ""
