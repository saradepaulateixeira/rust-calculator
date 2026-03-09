# Rust CLI Calculator

Uma calculadora simples de terminal construída em Rust para praticar conceitos básicos da linguagem.

## Objetivo

Este projeto foi criado como exercício inicial para aprender:

* estrutura básica de um programa em Rust
* leitura de entrada do usuário
* manipulação de `String`
* conversão de tipos (`parse`)
* controle de fluxo com `match`
* operações matemáticas
* tratamento básico de erros

## Funcionalidades

A calculadora permite executar quatro operações matemáticas:

* Soma
* Subtração
* Multiplicação
* Divisão

O usuário escolhe a operação e informa dois números pelo terminal.

## Exemplo de uso

```
=== Calculadora Rust ===

Escolha a operação:
1 → Soma
2 → Subtração
3 → Multiplicação
4 → Divisão

1
Digite o primeiro número:
10
Digite o segundo número:
5

Resultado: 15
```

## Como executar o projeto

### 1. Clonar o repositório

```
git clone <url-do-repositorio>
cd rust-calculator
```

### 2. Compilar e executar

```
cargo run
```

O Cargo irá:

1. compilar o projeto
2. executar o programa

## Estrutura do projeto

```
rust-calculator
│
├─ Cargo.toml
└─ src
   └─ main.rs
```

## Conceitos de Rust praticados

* `fn main()`
* `let` e mutabilidade
* leitura de entrada com `stdin`
* uso de `trim()` para limpar strings
* conversão de tipos com `parse()`
* controle de fluxo com `match`
* macros como `println!`

## Ferramentas utilizadas

* Rust
* Cargo
* Clippy
* Rustfmt

## Melhorias futuras

Algumas melhorias possíveis:

* loop para múltiplos cálculos
* tratamento de divisão por zero
* suporte a números negativos
* interface mais amigável
* suporte a mais operações matemáticas

## Licença

Projeto criado para fins educacionais.
