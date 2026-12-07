# pb — CLI PagBank

Uma ferramenta de linha de comando nativa em Rust que transforma as APIs do PagBank em comandos no seu terminal. Cem por cento código aberto.

## Filosofia

O PagBank expõe dezenas de endpoints REST — pedidos, pagamentos, recorrência, ClubPag, Connect OAuth2, chaves públicas, certificados digitais, chargebacks, transferências, EDI e mais. O `pb` empacota tudo isso numa única interface de terminal: rápida, tipada, sem dependências de runtime.

A arquitetura reflete dois públicos diferentes:

- **`pagbank-sdk`** — biblioteca Rust que qualquer outro projeto pode importar para consumir a API PagBank. Tipos fortemente tipados, tratamento de erros padronizado, idempotência automática.
- **`pb`** — binário CLI que consome a SDK. Escrito para o desenvolvedor que quer testar endpoints, automatizar tarefas ou integrar pagamentos em scripts shell.

## O que cobre

| Domínio | Comandos |
|---------|----------|
| Pedidos e Pagamentos | Criar, consultar, listar, pagar, capturar (total/parcial), cancelar (total/parcial), dividir |
| PIX | QR Code via cobrança, validade configurável e Pix Biometria (`jsr`) |
| Pagar com PagBank | QR Code da carteira digital (`arrangements: ["PAGBANK"]`) |
| Checkouts | Criar, ativar, inativar |
| Recorrência | Planos, assinantes, assinaturas, cupons, faturas, estornos, retentativas |
| ClubPag | Configurações, benefícios, cashback, cupons |
| Connect (OAuth2) | Aplicações, autorização, tokens |
| Contas e Chaves | Cadastro, chaves públicas |
| Certificados | Criação de certificado digital (mTLS) |
| Cartões | Tokenização/armazenamento (`POST /tokens/cards`) |
| Chargebacks | Consulta e envio de disputa (PDF) |
| Notificações | Preferências de webhook (criar, listar, alterar, excluir) |
| Transferências | P2P entre contas PagBank e PIX para outros bancos |
| EDI | Extratos transacional, financeiro, cashouts e saldos |
| Webhooks | Verificação SHA-256 (modelo antigo) e ECDSA P-256 (`x-payload-signature`) |
| Diagnóstico | `pb doctor` (configuração + conectividade) e `pb config path/reset` |

## Keywords

pagbank, pagseguro, CLI, pagamentos, boleto, pix, crédito, recorrência, assinaturas, fintech, rust

## Stack

- **Linguagem**: Rust 1.100+ (segurança de memória, zero custos de abstração)
- **HTTP**: `reqwest` com TLS nativo (rustls)
- **Async**: `tokio`
- **Serialização**: `serde` + `serde_json`
- **CLI**: `clap` (derive), `comfy-table` (tabelas), `dialoguer` (prompts interativos)
- **Distribuição**: crates.io, GitHub Releases, AUR, Homebrew, DEB, RPM

## Instalação

```
cargo install pagbank-cli              # crates.io
yay -S pagbank-cli-bin                   # AUR
brew install vinycalves/tap/pb          # Homebrew
dpkg -i pagbank-cli_0.3.0-1_amd64.deb  # Debian/Ubuntu
rpm -ivh pb-0.3.0-1.x86_64.rpm          # Fedora/RHEL
```

Ou baixe o binário direto da [última release](https://github.com/vinycalves/pagbank-cli/releases/latest).

## Começar

```bash
pb config init
pb auth login --token SEU_TOKEN

# PIX com QR Code (validade opcional)
pb orders create \
  --customer-name "Maria Silva" --customer-email maria@test.com --customer-tax-id 12345678909 \
  --item "Produto" --item-amount 1000 --method pix \
  --pix-expiration 2026-12-31T23:59:59-03:00 --pix --pix-save

# Pagar com PagBank (QR Code da carteira digital)
pb orders create \
  --customer-name "Maria Silva" --customer-email maria@test.com --customer-tax-id 12345678909 \
  --item "Produto" --item-amount 130 --method pagbank --pix

# Pix Biometria (vinculo autorizado no PagBank)
pb orders create \
  --customer-name "Maria Silva" --customer-email maria@test.com --customer-tax-id 12345678909 \
  --item "Produto" --item-amount 100 --method pix \
  --pix-enrollment-id ENRO_xxx --pix-user-tax-id 12345678909

# Captura e cancelamento parciais
pb orders capture CHAR_XXXX --amount 500
pb orders cancel CHAR_XXXX --amount 500

# Consultar a cobrança
pb orders charge CHAR_XXXX
```

Saída em tabela ou JSON (pipe para `jq`):

```bash
pb orders get ORDE_XXXX --output json | jq '.charges[] | select(.status == "PAID")'
```

Diagnóstico e localização da configuração:

```bash
pb doctor            # verifica instalação e configuração
pb doctor --connect  # também testa a conectividade com a API
pb config path       # mostra o caminho do arquivo de configuração
```

> Dica: defina `PB_CONFIG_DIR=/caminho/personalizado` para usar outro diretório de configuração.

## Projeto

```
pagbank-cli/
├── sdk/         # pagbank-sdk — biblioteca reutilizável
├── cli/         # pb          — binário CLI
└── dist/        # pacotes AUR, Homebrew, etc.
```

## Documentação

- [`docs/api-pagbank.md`](docs/api-pagbank.md) — mapeamento completo da API PagBank: fluxos, relações entre endpoints, e mapeamento CLI → API

## Licença

MIT
