# Changelog

Todos os notáveis alterações neste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.0.0/),
e este projeto adere ao [Semantic Versioning](https://semver.org/lang/pt-BR/).

## [0.1.1] - 2026-07-22

### Added
- Testes unitários: Environment, Service, PagBankError, todos os modelos
- Testes unitários: PbConfig (CLI), serialização/desserialização TOML
- Mensagem de report de bugs em errors: reportar em https://github.com/vinycalves/pagbank-cli/issues
- Workflow CI (fmt, check, test, clippy) em push/PR
- Workflow release (crates.io, GitHub Release, AUR, Homebrew, .deb, .rpm)

### Fixed
- Compatibilidade sha2 v0.11 (LowerHex não implementado para GenericArray)
- Feature rustls-tls renomeada para rustls no reqwest 0.13
- Dependências pinadas para versões específicas

## [Unreleased]

## [0.3.0] - 2026-12-07

### Added
- **Pix Biometria**: `charges.payment_method.pix.jsr` com `--pix-enrollment-id` e
  `--pix-user-tax-id` em `pb orders create` e `pb orders pay`
- **Pagar com PagBank**: método `pagbank` em `pb orders create` gera `qr_codes`
  com `arrangements: ["PAGBANK"]` (carteira digital), com `--qr-amount` e
  `--qr-expiration`
- Validade do QR Code PIX configurável via `--pix-expiration`
- `pb orders charge <charge_id>` para consultar um pagamento (`GET /charges/{id}`)
- **Webhooks**: `pb webhooks verify-ecdsa` valida `x-payload-signature` com
  ECDSA P-256/SHA-256 e chave pública `webhook`
- Captura e cancelamento parciais: `--amount` em `pb orders capture` e
  `pb orders cancel`
- `--soft-descriptor` em `pb orders create` e `pb orders pay`
- `--card-encrypted` em `pb orders create` e `pb orders pay` para integradores
  sem certificação PCI
- `--encrypted` em `pb orders card-store` para tokenização sem PCI
- **Checkout**: `pb checkouts create` atualizado para o contrato atual da API
  (`items` obrigatório, cliente, frete, `payment_methods` como objetos,
  notificações, expiração e `return_url`)
- Modelos `Checkout`, `CheckoutItem`, `CheckoutCustomer`,
  `CheckoutPaymentMethod` e `CreateCheckoutRequest` atualizados
- **Chaves públicas**: tipos `card` e `webhook`; criação, consulta e alteração
  agora usam o tipo no caminho (`/public-keys/{type}`)
- Modelos `Jsr` (Pix Biometria), `StoredCard` (tokenização) e campo
  `Charge.qr_code` (objeto único retornado pela API)
- Campos `Card.encrypted`, `Pix.expiration_date` e `Charge.metadata`

### Changed
- `pb orders card-store` usa `POST /tokens/cards` com corpo plano (antes usava
  `POST /cards` com o cartão dentro do objeto `card`)
- `pb keys get` e `pb keys update` recebem o tipo (`card`/`webhook`) em vez de ID
- `charges::store_card` retorna `StoredCard` tipado
- `charges::cancel` aceita corpo opcional com valor parcial
- Pedidos com `--item-qty` maior que 1 calculam a cobrança pelo total
  (valor unitário × quantidade)
- `--qr-amount` agora é exclusivo do método `pagbank`; para PIX use
  `--pix-expiration`
- Dependências atualizadas: reqwest 0.13.5, clap 4.6.10, comfy-table 8, dirs 7,
  base64 0.23, toml 1.2, tokio 1.54, uuid 1.29, entre outras
- Adicionada `p256` para verificação ECDSA dos webhooks
- Removidas dependências não utilizadas: `colored`, `qrcode`, `reqwest` (CLI) e
  `chrono` (SDK)

### Fixed
- Endpoint de tokenização de cartão desatualizado (`/cards` → `/tokens/cards`)
- Contrato de criação de Checkout desatualizado (`name`/`amount` → `items`)
- `Link` não aceitava `method` (usado nos links de Checkout) e quebrava a
  desserialização quando `type` estava ausente
- `PublicKey.created_at` numérico quebrava a desserialização da chave
- `payment_response.code` numérico quebrava a desserialização do pagamento
- QR Code de `qr_codes` (Pagar com PagBank) não era encontrado por
  `--pix`/`--pix-save`
- Erros da API sem `code` em `error_messages` agora usam `message` como código

### Toolchain
- Rust 1.100: `rust-toolchain.toml`, `mise.toml`, `rust-version` no workspace e
  toolchain fixada no CI

## [0.2.0] - 2026-11-08

### Added
- Comando `pb config path` exibe o caminho do arquivo de configuração
- Comando `pb config reset` restaura a configuração padrão
- Comando `pb doctor` diagnostica instalação/configuração (com `--connect` testa a API)
- Validação de e-mail, CPF/CNPJ (dígitos verificadores) e cartão (algoritmo de Luhn,
  mês/ano de validade e CVV) em `orders create/pay`, `accounts create` e `subscribers create`
- Suporte à variável `PB_CONFIG_DIR` para customizar o diretório de configuração (e testes)
- Testes unitários para validadores, config, cliente do SDK (token/erros) e doctor
- **Chargebacks**: `pb chargebacks get`, `pb chargebacks dispute --file` (upload multipart de PDF)
  e `pb chargebacks get-dispute`; modelos `Chargeback`, `ChargebackTransaction`, `Dispute`
- **API de Notificação**: comando `pb notifications create|get|list|update|delete` para
  `/notifications/preferences` (eventos `CHARGEBACK`, `ENROLLMENT`, `CANCELLATION`, `ORDER.CHARGE`)
- **Transferências**: comandos `pb transfers create|get|list` para P2P e PIX em
  `https://secure.api.pagseguro.com/transfers`, com `transfer_token` separado
- **EDI**: comando `pb edi movements` para extratos `transactional`, `financial`, `cashouts`
  e `balances`, com autenticação Basic (`edi_user`/`edi_token`) e base
  `https://edi.api.pagbank.com.br`
- **Estornos recorrentes**: `pb invoices get-refund <refund_id>` (`GET /refunds/{id}`)
- Cliente HTTP: métodos `patch`, `post_multipart` e `get_edi` (Basic auth)
- Serviços `Service::Transfer` e `Service::Edi`
- Configuração: `transfer_token`, `edi_user` e `edi_token` (`pb config set/get`)
- Modelos de charge: `ChargeFees`/`ChargeInterest` (`amount.fees.buyer.interest`),
  `TokenData`, `AuthenticationMethod`, `Recurring`, `sub_merchant` e `notification_urls`
- Documentação: seções de Chargeback, Notificação, Transferências e EDI em
  `docs/api-pagbank.md` e README da SDK

### Changed
- `pb` agora é compilado em release com LTO thin, codegen-units=1 e strip (binário menor e mais rápido)
- Refatoração: `make_client` duplicado em 13 comandos centralizado em `cli/src/client.rs`

### Fixed
- Atributo `#[test]` duplicado em `cli/src/errors.rs`
- `qr_amount` não era validado (agora rejeita valores <= 0)

### Performance
- `pb orders create --pix` não lê mais o arquivo de configuração do disco e não cria um novo
  client HTTP por execução: reutiliza o client do SDK (`get_url_text`)

## [0.1.8] - 2026-08-08

### Security
- `config.toml` agora é gravado com permissões `0600` (tokens não ficam legíveis por outros usuários)
- Comparação de assinatura em `webhooks verify` agora é constant-time (mitiga timing attack)
- `pb config init` usa input mascarado (dialoguer Password) para token e token de recorrência

### Changed
- Removida dependência não utilizada `secrecy` do SDK

## [0.1.7] - 2026-07-27

### Fixed
- Release workflow: `--allow-dirty` no cargo publish do pb (sed altera Cargo.toml)
- Release workflow: bump para 0.1.7 (0.1.6 já publicado no crates.io)

## [0.1.6] - 2026-07-27

### Added
- `Service::Sdk` para endpoints do SDK (checkout-sdk / 3DS)
- Modelos: `DeepLink`, `CreateDeepLink`, `CreateQrCode.arrangements` (Pagar com PagBank QR Code)
- Modelos: `Dwo`, `DwoSubMerchant`, `DwoReceiver` (SDWO - carteiras digitais escalonadas)
- Modelo: `CardWallet` (Apple Pay / Google Pay)
- Modelos: `SellerRefund`, `SellerRefundPayment` (estornos do vendedor)
- Endpoint: `GET /refunds` — listar estornos do vendedor (recorrência)
- `parse_list` agora suporta chaves `payments` e `refunds`

### Fixed
- **3DS Session**: endpoint corrigido de `POST /authentication-sessions` → `POST /checkout-sdk/sessions` via `Service::Sdk`
- **Retentativa manual**: endpoint corrigido de `PUT /retries/{id}/retry` → `PUT /subscriptions/{subsID}/retry`
- **Chave de criptografia**: caminho corrigido de `/encryption-keys` (plural) → `/encryption-key` (singular)

### CLI - Novos comandos
- `pb connect authorize-sms` — solicitar autorização Connect via SMS
- `pb orders 3ds-session` — criar sessão de autenticação 3DS
- `pb subscriptions delete-coupons <id>` — remover cupons de uma assinatura
- `pb invoices list-payments` — listar pagamentos com filtros (status, data, método)
- `pb invoices list-seller-refunds` — listar estornos do vendedor
- `pb preferences get|update|encryption-key-get|encryption-key-create` — preferências
- `pb retries get|update|manual-retry` — retentativas de cobrança

## [0.1.5] - 2026-07-22

### Added
- CARGO_REGISTRY_TOKEN configurado — publish automático no crates.io

## [0.1.4] - 2026-07-22

### Added
- Reposicionamento do `dev` para sincronizar com `main`

## [0.1.3] - 2026-07-22

### Added
- Tradução de erros da API para português (errors.rs)
- PIX QR code: `--pix` (exibir base64) e `--pix-save` (exportar PNG)
- Autocomplete: `pb completion bash|zsh|fish|powershell|elvish`
- Docs completa da API PagBank em `docs/api-pagbank.md`
- AUR: pacote `pagbank-cli-bin` publicado
- CI/CD: release automática (crates.io, GitHub Release, AUR, Homebrew, .deb, .rpm)
- Testes: 35 testes unitários
- `--help` descritivo em todos os argumentos

### Fixed
- `auth status`: remove chamada inválida a `/accounts/me`
- `orders list`: busca por `charge_id` (único parâmetro aceito)
- `accounts create`: adiciona `type` e `tos_acceptance`
- `keys create`: adiciona `--type` obrigatório
- PIX: `expiration_date` e `holder` no payment_method
- `exp_month`/`exp_year`: aceita string ou int na desserialização

### Added
- Workspace com dois crates: `pagbank-sdk` e `pb`
- SDK completa com HTTP client assíncrono (reqwest + tokio)
- Autenticação via Bearer token e OAuth2 (Connect)
- Geração automática de idempotency key (UUID v4)
- Tratamento de erros padronizado (`PagBankError`)
- Suporte a 3 serviços: Principal, Recorrência e Secure
- Suporte a 2 ambientes: Sandbox e Production
- Configuração via arquivo TOML (`~/.config/pb/config.toml`) e variáveis de ambiente
- CLI com 14 módulos de comandos:
  - `auth` — gerenciamento de autenticação
  - `config` — configurações do CLI
  - `keys` — chaves públicas
  - `connect` — OAuth2 e aplicações Connect
  - `certs` — certificados digitais (mTLS)
  - `accounts` — cadastro de contas
  - `orders` — pedidos, pagamentos, splits, taxas, armazenamento de cartão
  - `checkouts` — Checkouts PagBank
  - `plans` — planos de recorrência
  - `subscribers` — assinantes
  - `subscriptions` — assinaturas
  - `coupons` — cupons de desconto
  - `invoices` — faturas, pagamentos e estornos
  - `clubpag` — ClubPag (benefícios, cashback, cupons)
  - `webhooks` — verificação de autenticidade
- Output em tabela (comfy-table) e JSON
- Suporte a pipes e jq
- Flags globais: `-e`, `-o`, `--verbose`, `--config`

### SDK - Endpoints implementados

- **Orders**: create, get, list, pay, get_split, release_split
- **Charges**: capture, cancel, get_costs, store_card, create_3ds_session
- **Checkouts**: create, get, activate, deactivate
- **Plans**: create, get, list, update, activate, deactivate
- **Subscribers**: create, get, list, update, update_payment
- **Subscriptions**: create, get, list, update, cancel, suspend, activate, delete_coupons
- **Coupons**: create, get, list, activate, deactivate
- **Invoices**: get, list_payments, list_all_payments, create_refund, list_refunds, get_payment
- **Retries**: get, update, retry_now
- **Connect**: create_app, get_app, get_authorize_url, create_sms_auth, create_token, refresh_token, revoke_token
- **Accounts**: create, get
- **Public Keys**: create, get, update
- **Certificates**: create
- **Preferences**: get_preferences, update_preferences, get_encryption_keys, update_encryption_keys
- **ClubPag**: get_settings, update_settings, identify_purchase, list_benefits, redeem_benefit, get_cashback, list_coupons

### Models implementados

- Order, Charge, Plan, Subscriber, Subscription, Coupon
- Checkout, ClubPag (benefits, cashback, coupons, settings)
- Invoice, Retry
- Connect (app, token)
- Account, PublicKey, Certificate
- Common (Address, Amount, Item, Phone, QR Code, Shipping, Split, etc.)
