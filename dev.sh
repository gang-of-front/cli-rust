#!/bin/bash

# Script para executar Rust com live reload
# Uso: ./dev.sh

# Verificar se cargo-watch está instalado
if ! command -v cargo-watch &> /dev/null; then
    echo "⚠️  cargo-watch não está instalado!"
    echo "📦 Instalando cargo-watch..."
    cargo install cargo-watch
    echo "✅ Instalação concluída!"
    echo ""
fi

echo "🔄 Iniciando live reload..."
echo "💡 O código será recompilado automaticamente quando você salvar arquivos"
echo "🛑 Pressione Ctrl+C para parar"
echo ""

# Executar com live reload (limpar tela e executar)
cargo watch -c -x run

