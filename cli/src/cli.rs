use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "pb",
    about = "CLI para as APIs do PagBank",
    version,
    long_about = "CLI completa em Rust para consumir as APIs do PagBank. 
Documentação: https://github.com/vinycalves/pagbank-cli
Reporte bugs: https://github.com/vinycalves/pagbank-cli/issues"
)]
pub struct Cli {
    #[arg(
        short,
        long,
        global = true,
        help = "Ambiente da API (sandbox ou production)"
    )]
    pub environment: Option<String>,

    #[arg(
        short,
        long,
        global = true,
        value_name = "FORMAT",
        default_value = "table",
        help = "Formato de saída (table ou json)"
    )]
    pub output: OutputFormat,

    #[arg(long, global = true, help = "Exibir informações de depuração")]
    pub verbose: bool,

    #[arg(
        long,
        global = true,
        help = "Caminho customizado para o arquivo de configuração"
    )]
    pub config: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Gerenciar autenticação")]
    Auth {
        #[command(subcommand)]
        action: AuthAction,
    },
    #[command(about = "Configurações do CLI")]
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    #[command(about = "Gerenciar chaves públicas")]
    Keys {
        #[command(subcommand)]
        action: KeysAction,
    },
    #[command(about = "Gerenciar aplicações Connect (OAuth2)")]
    Connect {
        #[command(subcommand)]
        action: ConnectAction,
    },
    #[command(about = "Gerenciar certificados digitais (mTLS)")]
    Certs {
        #[command(subcommand)]
        action: CertsAction,
    },
    #[command(about = "Gerenciar contas de recebedor (sellers)")]
    Accounts {
        #[command(subcommand)]
        action: AccountsAction,
    },
    #[command(about = "Gerenciar pedidos e pagamentos")]
    Orders {
        #[command(subcommand)]
        action: OrdersAction,
    },
    #[command(about = "Gerenciar checkouts PagBank")]
    Checkouts {
        #[command(subcommand)]
        action: CheckoutsAction,
    },
    #[command(about = "Gerenciar planos de recorrência")]
    Plans {
        #[command(subcommand)]
        action: PlansAction,
    },
    #[command(about = "Gerenciar assinantes (clientes da recorrência)")]
    Subscribers {
        #[command(subcommand)]
        action: SubscribersAction,
    },
    #[command(about = "Gerenciar assinaturas (vínculo plano + assinante)")]
    Subscriptions {
        #[command(subcommand)]
        action: SubscriptionsAction,
    },
    #[command(about = "Gerenciar cupons de desconto")]
    Coupons {
        #[command(subcommand)]
        action: CouponsAction,
    },
    #[command(about = "Gerenciar faturas e estornos")]
    Invoices {
        #[command(subcommand)]
        action: InvoicesAction,
    },
    #[command(about = "Consultar chargebacks e enviar disputas (defesas)")]
    Chargebacks {
        #[command(subcommand)]
        action: ChargebacksAction,
    },
    #[command(about = "Gerenciar preferências de notificação (webhooks)")]
    Notifications {
        #[command(subcommand)]
        action: NotificationsAction,
    },
    #[command(about = "Realizar e consultar transferências P2P e PIX")]
    Transfers {
        #[command(subcommand)]
        action: TransfersAction,
    },
    #[command(about = "Consultar extratos EDI (transacional, financeiro, cashouts, saldos)")]
    Edi {
        #[command(subcommand)]
        action: EdiAction,
    },
    #[command(about = "Gerenciar ClubPag (benefícios, cashback, cupons)")]
    Clubpag {
        #[command(subcommand)]
        action: ClubPagAction,
    },
    #[command(about = "Verificar autenticidade de webhooks (SHA-256 ou ECDSA)")]
    Webhooks {
        #[command(subcommand)]
        action: WebhooksAction,
    },
    #[command(
        about = "Gerenciar preferências de notificação e chaves de criptografia (recorrência)"
    )]
    Preferences {
        #[command(subcommand)]
        action: PreferencesAction,
    },
    #[command(about = "Gerenciar retentativas de cobrança (recorrência)")]
    Retries {
        #[command(subcommand)]
        action: RetriesAction,
    },
    #[command(about = "Gerar script de autocomplete para o shell")]
    Completion { shell: Shell },
    #[command(about = "Diagnosticar a instalação e configuração do CLI (doctor)")]
    Doctor {
        #[arg(long, help = "Testar também a conectividade com a API do PagBank")]
        connect: bool,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    #[clap(name = "powershell")]
    Powershell,
    Elvish,
}

#[derive(Subcommand)]
pub enum AuthAction {
    #[command(about = "Salvar token de autenticação no config")]
    Login {
        #[arg(
            short,
            long,
            help = "Token de autenticação Bearer do PagBank (obter no painel PagBank)"
        )]
        token: String,
    },
    #[command(about = "Remover token de autenticação do config")]
    Logout,
    #[command(about = "Exibir status da autenticação atual")]
    Status,
}

#[derive(Subcommand)]
pub enum ConfigAction {
    #[command(about = "Iniciar configuração interativa (assistente passo a passo)")]
    Init,
    #[command(about = "Definir um valor de configuração")]
    Set { key: String, value: String },
    #[command(about = "Obter o valor de uma chave de configuração")]
    Get { key: String },
    #[command(about = "Exibir configuração completa")]
    Show,
    #[command(about = "Exibir o caminho do arquivo de configuração")]
    Path,
    #[command(about = "Redefinir a configuração para os valores padrão")]
    Reset,
}

#[derive(Subcommand)]
pub enum KeysAction {
    #[command(about = "Criar nova chave pública (card ou webhook)")]
    Create {
        #[arg(
            long,
            help = "Tipo da chave: card (criptografia/3DS) ou webhook (validação de notificações)"
        )]
        r#type: String,
    },
    #[command(about = "Consultar chave pública pelo tipo (card ou webhook)")]
    Get {
        #[arg(help = "Tipo da chave: card ou webhook")]
        r#type: String,
    },
    #[command(about = "Alterar (regenerar) a chave pública do tipo informado")]
    Update {
        #[arg(help = "Tipo da chave: card ou webhook")]
        r#type: String,
    },
}

#[derive(Subcommand)]
pub enum ConnectAction {
    #[command(about = "Criar nova aplicação OAuth2 Connect")]
    AppCreate {
        #[arg(short, long, help = "Nome da aplicação (ex: 'Minha Loja Online')")]
        name: String,
        #[arg(long, help = "Descrição da aplicação")]
        description: Option<String>,
        #[arg(long, help = "URL do site da aplicação")]
        site: Option<String>,
        #[arg(
            long,
            help = "URL de redirecionamento OAuth (para onde o usuário volta após autorizar)"
        )]
        redirect_uri: Option<String>,
        #[arg(long, help = "URL do logo da aplicação")]
        logo: Option<String>,
    },
    #[command(about = "Consultar dados de uma aplicação Connect")]
    AppGet {
        #[arg(help = "ID da aplicação Connect (retornado no app-create)")]
        id: String,
    },
    #[command(about = "Gerar URL de autorização OAuth2 para redirecionar o usuário")]
    Authorize {
        #[arg(long, help = "ID da aplicação Connect")]
        app_id: String,
        #[arg(
            long,
            help = "URL de redirecionamento (deve bater com o cadastrado na app)"
        )]
        redirect_uri: String,
        #[arg(
            long,
            default_value = "charge",
            help = "Escopo de permissões (ex: charge, payments)"
        )]
        scope: String,
    },
    #[command(about = "Trocar código de autorização por access token")]
    Token {
        #[arg(long, help = "Código de autorização recebido após o redirect OAuth")]
        code: String,
    },
    #[command(about = "Renovar access token expirado")]
    TokenRefresh {
        #[arg(long, help = "Refresh token recebido junto com o access token")]
        refresh_token: String,
    },
    #[command(about = "Revogar access token (invalida o token imediatamente)")]
    TokenRevoke {
        #[arg(long, help = "Access token a ser revogado")]
        token: String,
    },
    #[command(about = "Solicitar autorização via SMS para o Connect")]
    AuthorizeSms {
        #[arg(long, help = "Agência bancária do cliente PagBank")]
        bank_branch: String,
        #[arg(long, help = "Número da conta bancária do cliente PagBank")]
        account_number: String,
    },
}

#[derive(Subcommand)]
pub enum CertsAction {
    #[command(about = "Criar certificado digital para autenticação mTLS")]
    Create {
        #[arg(long, help = "Conteúdo ou caminho do certificado .p12")]
        certificate: String,
        #[arg(long, help = "Senha do certificado")]
        password: String,
    },
}

#[derive(Subcommand)]
pub enum AccountsAction {
    #[command(about = "Criar conta de recebedor (seller) para split de pagamentos")]
    Create {
        #[arg(
            long,
            help = "Identificador único da conta no seu sistema (ex: 'vend-001')"
        )]
        reference_id: String,
        #[arg(long, help = "Nome completo ou razão social do recebedor")]
        name: String,
        #[arg(long, help = "E-mail do recebedor")]
        email: String,
        #[arg(long, help = "CPF ou CNPJ do recebedor (apenas números)")]
        tax_id: String,
        #[arg(
            long,
            default_value = "SELLER",
            help = "Tipo da conta (SELLER, MERCHANT, etc.)"
        )]
        r#type: String,
        #[arg(long, help = "IP da requisição de aceite dos termos de uso")]
        tos_ip: String,
    },
    #[command(about = "Consultar dados de uma conta pelo ID")]
    Get {
        #[arg(help = "ID da conta PagBank (ex: ACC_XXXX)")]
        id: String,
    },
}

#[derive(Subcommand)]
pub enum OrdersAction {
    #[command(about = "Criar um novo pedido com cobrança")]
    Create {
        #[arg(
            long,
            help = "Identificador do pedido no seu sistema (ex: 'ped-2024-001')"
        )]
        reference_id: Option<String>,
        #[arg(long, help = "Nome completo do cliente")]
        customer_name: String,
        #[arg(long, help = "E-mail do cliente")]
        customer_email: String,
        #[arg(long, help = "CPF ou CNPJ do cliente (apenas números)")]
        customer_tax_id: String,
        #[arg(long, help = "Nome do produto/serviço (ex: 'Assinatura Premium')")]
        item: String,
        #[arg(long, default_value = "1", help = "Quantidade de itens")]
        item_qty: i32,
        #[arg(
            long,
            help = "Valor unitário do item em centavos (ex: 1000 = R$ 10,00)"
        )]
        item_amount: i64,
        #[arg(
            long,
            help = "Método de pagamento: pix, pagbank, credit_card, debit_card"
        )]
        method: String,
        #[arg(
            long,
            help = "Número do cartão de crédito/débito (completo, sem espaços)"
        )]
        card_number: Option<String>,
        #[arg(long, help = "Mês de validade do cartão (1-12)")]
        card_exp_month: Option<i32>,
        #[arg(long, help = "Ano de validade do cartão (ex: 2027)")]
        card_exp_year: Option<i32>,
        #[arg(long, help = "Código de segurança do cartão (CVV)")]
        card_cvv: Option<String>,
        #[arg(long, help = "Nome do titular do cartão (como está gravado no cartão)")]
        card_holder_name: Option<String>,
        #[arg(long, help = "CPF/CNPJ do titular do cartão")]
        card_holder_tax_id: Option<String>,
        #[arg(long, help = "Número de parcelas (apenas crédito)")]
        installments: Option<i32>,
        #[arg(
            long,
            help = "Nome exibido na fatura do cliente (soft descriptor, apenas cartão de crédito)"
        )]
        soft_descriptor: Option<String>,
        #[arg(
            long,
            help = "URL de notificação (webhook) para receber atualizações do pedido"
        )]
        notification_url: Option<String>,
        #[arg(
            long,
            help = "Valor do QR Code Pagar com PagBank em centavos (método pagbank)"
        )]
        qr_amount: Option<i64>,
        #[arg(
            long,
            help = "Data de expiração do QR Code (ISO 8601, ex: 2026-12-31T23:59:59-03:00)"
        )]
        qr_expiration: Option<String>,
        #[arg(
            long,
            help = "Validade do QR Code PIX (ISO 8601, ex: 2026-12-31T23:59:59-03:00)"
        )]
        pix_expiration: Option<String>,
        #[arg(
            long,
            help = "ID do vínculo de Pix Biometria (enrollment_id, retornado pelo PagBank)"
        )]
        pix_enrollment_id: Option<String>,
        #[arg(long, help = "CPF do titular do vínculo de Pix Biometria")]
        pix_user_tax_id: Option<String>,
        #[arg(
            long,
            help = "Criptograma do cartão (para integradores sem certificação PCI; substitui os dados abertos do cartão)"
        )]
        card_encrypted: Option<String>,
        #[arg(
            long,
            help = "Exibir QR Code (PIX ou Pagar com PagBank) no terminal (base64)"
        )]
        pix: bool,
        #[arg(long, num_args = 0..=1, help = "Salvar QR Code como imagem PNG (padrão: qrcode-{id}.png)")]
        pix_save: Option<String>,
    },
    #[command(about = "Consultar pedido pelo ID PagBank")]
    Get {
        #[arg(help = "ID do pedido PagBank (ex: ORDE_XXXX-XXXX)")]
        id: String,
    },
    #[command(about = "Consultar pagamento (cobrança) pelo ID")]
    Charge {
        #[arg(help = "ID da cobrança (ex: CHAR_XXXX-XXXX)")]
        charge_id: String,
    },
    #[command(about = "Buscar pedido por ID da cobrança (charge)")]
    List {
        #[arg(long, help = "ID da cobrança (charge) para localizar o pedido")]
        charge_id: String,
    },
    #[command(about = "Pagar um pedido (após criado)")]
    Pay {
        order_id: String,
        #[arg(long, help = "Método de pagamento: pix, credit_card, debit_card")]
        method: String,
        #[arg(long, help = "Número do cartão")]
        card_number: Option<String>,
        #[arg(long, help = "Mês de validade do cartão")]
        card_exp_month: Option<i32>,
        #[arg(long, help = "Ano de validade do cartão")]
        card_exp_year: Option<i32>,
        #[arg(long, help = "Código de segurança do cartão (CVV)")]
        card_cvv: Option<String>,
        #[arg(long, help = "Nome do titular do cartão")]
        card_holder_name: Option<String>,
        #[arg(long, help = "CPF/CNPJ do titular do cartão")]
        card_holder_tax_id: Option<String>,
        #[arg(long, help = "Número de parcelas (apenas crédito)")]
        installments: Option<i32>,
        #[arg(long, help = "Nome exibido na fatura do cliente (soft descriptor)")]
        soft_descriptor: Option<String>,
        #[arg(
            long,
            help = "ID do cartão armazenado anteriormente (alternativa ao número)"
        )]
        card_id: Option<String>,
        #[arg(
            long,
            help = "Criptograma do cartão (para integradores sem certificação PCI)"
        )]
        card_encrypted: Option<String>,
        #[arg(long, help = "Validade do QR Code PIX (ISO 8601)")]
        pix_expiration: Option<String>,
        #[arg(long, help = "ID do vínculo de Pix Biometria (enrollment_id)")]
        pix_enrollment_id: Option<String>,
        #[arg(long, help = "CPF do titular do vínculo de Pix Biometria")]
        pix_user_tax_id: Option<String>,
    },
    #[command(about = "Capturar pagamento autorizado")]
    Capture {
        #[arg(help = "ID da cobrança (charge) a ser capturada")]
        charge_id: String,
        #[arg(
            long,
            help = "Valor a capturar em centavos (omita para capturar o valor total)"
        )]
        amount: Option<i64>,
    },
    #[command(about = "Cancelar pagamento (estorno total ou parcial)")]
    Cancel {
        #[arg(help = "ID da cobrança (charge) a ser cancelada")]
        charge_id: String,
        #[arg(
            long,
            help = "Valor a estornar em centavos (omita para estornar o valor total)"
        )]
        amount: Option<i64>,
    },
    #[command(about = "Consultar divisão do pagamento (splits)")]
    Split {
        #[arg(help = "ID do pedido (order) para consultar split")]
        order_id: String,
    },
    #[command(about = "Liberar divisão com custódia")]
    SplitRelease {
        #[arg(help = "ID do pedido (order) para liberar split")]
        order_id: String,
    },
    #[command(about = "Consultar taxas de uma transação")]
    Fees {
        #[arg(help = "ID da cobrança (charge) para consultar taxas")]
        charge_id: String,
    },
    #[command(about = "Criar sessão de autenticação 3DS")]
    ThreeDsSession,
    #[command(about = "Validar e armazenar cartão para uso futuro")]
    CardStore {
        #[arg(long, help = "Número do cartão (apenas integradores PCI)")]
        number: Option<String>,
        #[arg(
            long,
            help = "Criptograma do cartão (integradores sem PCI; substitui os dados abertos)"
        )]
        encrypted: Option<String>,
        #[arg(long, help = "Mês de validade (apenas integradores PCI)")]
        exp_month: Option<i32>,
        #[arg(long, help = "Ano de validade (apenas integradores PCI)")]
        exp_year: Option<i32>,
        #[arg(long, help = "Código de segurança (CVV, apenas integradores PCI)")]
        security_code: Option<String>,
        #[arg(long, help = "Nome do titular do cartão")]
        holder_name: Option<String>,
        #[arg(long, help = "CPF/CNPJ do titular do cartão")]
        holder_tax_id: Option<String>,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum CheckoutsAction {
    #[command(about = "Criar um checkout personalizado")]
    Create {
        #[arg(long, help = "Identificador do checkout no seu sistema")]
        reference_id: Option<String>,
        #[arg(long, help = "Nome do produto/serviço")]
        item: String,
        #[arg(long, default_value = "1", help = "Quantidade do item")]
        item_qty: i32,
        #[arg(long, help = "Valor unitário do item em centavos (ex: 1990)")]
        item_amount: i64,
        #[arg(long, help = "Descrição do item")]
        item_description: Option<String>,
        #[arg(long, help = "URL da imagem do item (PNG/JPG, máx. 15 MB)")]
        item_image_url: Option<String>,
        #[arg(long, help = "Nome do cliente")]
        customer_name: Option<String>,
        #[arg(long, help = "E-mail do cliente")]
        customer_email: Option<String>,
        #[arg(long, help = "CPF/CNPJ do cliente")]
        customer_tax_id: Option<String>,
        #[arg(long, help = "DDI do telefone do cliente (ex: +55)")]
        customer_phone_country: Option<String>,
        #[arg(long, help = "DDD do telefone do cliente")]
        customer_phone_area: Option<String>,
        #[arg(long, help = "Número do telefone do cliente")]
        customer_phone_number: Option<String>,
        #[arg(
            long,
            help = "Permitir alteração dos dados do cliente no checkout (padrão: true)"
        )]
        customer_modifiable: Option<bool>,
        #[arg(long, help = "Valor adicional em centavos")]
        additional_amount: Option<i64>,
        #[arg(long, help = "Valor de desconto em centavos")]
        discount_amount: Option<i64>,
        #[arg(long, help = "Nome exibido na fatura do cartão (máx. 17 caracteres)")]
        soft_descriptor: Option<String>,
        #[arg(long, help = "URL para redirecionar após o pagamento")]
        redirect_url: Option<String>,
        #[arg(long, help = "Tempo de espera do redirect em segundos (máx. 120)")]
        redirect_waiting_time: Option<i32>,
        #[arg(long, help = "URL para retornar à loja após pagar ou cancelar")]
        return_url: Option<String>,
        #[arg(long, help = "URL de notificação de atualizações do checkout")]
        notification_url: Option<String>,
        #[arg(long, help = "URL de notificação de atualizações do pagamento")]
        payment_notification_url: Option<String>,
        #[arg(
            long,
            help = "Data de expiração do checkout (ISO 8601; padrão: criação + 2h)"
        )]
        expiration_date: Option<String>,
        #[arg(
            long,
            help = "Métodos aceitos separados por vírgula: CREDIT_CARD, DEBIT_CARD, BOLETO, PIX"
        )]
        payment_methods: Option<String>,
        #[arg(
            long,
            value_parser = ["FIXED", "FREE", "CALCULATE"],
            help = "Tipo de frete: FIXED, FREE ou CALCULATE"
        )]
        shipping_type: Option<String>,
        #[arg(long, help = "Valor do frete em centavos (obrigatório se FIXED)")]
        shipping_amount: Option<i64>,
    },
    #[command(about = "Consultar checkout pelo ID")]
    Get {
        #[arg(help = "ID do checkout PagBank")]
        id: String,
    },
    #[command(about = "Ativar checkout")]
    Activate {
        #[arg(help = "ID do checkout a ser ativado")]
        id: String,
    },
    #[command(about = "Inativar checkout")]
    Deactivate {
        #[arg(help = "ID do checkout a ser inativado")]
        id: String,
    },
}

#[derive(Subcommand)]
pub enum PlansAction {
    #[command(about = "Criar plano de assinatura recorrente")]
    Create {
        #[arg(long, help = "Nome do plano (ex: 'Premium Mensal')")]
        name: String,
        #[arg(long, help = "Valor em centavos (ex: 4990 = R$ 49,90)")]
        amount: i64,
        #[arg(long, help = "Período de cobrança: month, year, week")]
        period: String,
        #[arg(long, help = "Descrição detalhada do plano")]
        description: Option<String>,
        #[arg(long, help = "Identificador do plano no seu sistema")]
        reference_id: Option<String>,
        #[arg(long, help = "Taxa de adesão única em centavos")]
        setup_fee: Option<i64>,
        #[arg(
            long,
            help = "Número máximo de ciclos de cobrança (deixe vazio para indefinido)"
        )]
        billing_cycles: Option<i32>,
        #[arg(long, help = "Duração do período de teste gratuito")]
        trial_length: Option<i32>,
        #[arg(long, help = "Unidade do período de teste: day, month")]
        trial_unit: Option<String>,
    },
    #[command(about = "Consultar plano pelo ID")]
    Get {
        #[arg(help = "ID do plano PagBank")]
        id: String,
    },
    #[command(about = "Listar planos cadastrados")]
    List {
        #[arg(long, default_value = "1", help = "Número da página")]
        page: i32,
        #[arg(long, default_value = "20", help = "Itens por página")]
        per_page: i32,
    },
    #[command(about = "Alterar dados de um plano")]
    Update {
        id: String,
        #[arg(long, help = "Novo nome do plano")]
        name: Option<String>,
        #[arg(long, help = "Novo valor em centavos")]
        amount: Option<i64>,
        #[arg(long, help = "Nova descrição")]
        description: Option<String>,
    },
    #[command(about = "Ativar plano")]
    Activate {
        #[arg(help = "ID do plano a ser ativado")]
        id: String,
    },
    #[command(about = "Inativar plano")]
    Deactivate {
        #[arg(help = "ID do plano a ser inativado")]
        id: String,
    },
}

#[derive(Subcommand)]
pub enum SubscribersAction {
    #[command(about = "Criar assinante (cliente da recorrência)")]
    Create {
        #[arg(long, help = "Nome completo do assinante")]
        name: String,
        #[arg(long, help = "E-mail do assinante")]
        email: String,
        #[arg(long, help = "CPF ou CNPJ do assinante (apenas números)")]
        tax_id: String,
        #[arg(long, help = "Identificador do assinante no seu sistema")]
        reference_id: Option<String>,
        #[arg(long, help = "DDD do telefone (ex: 11)")]
        phone_area: Option<String>,
        #[arg(long, help = "Número do telefone")]
        phone_number: Option<String>,
        #[arg(long, help = "Tipo do telefone (MOBILE, HOME, WORK)")]
        phone_type: Option<String>,
    },
    #[command(about = "Consultar assinante pelo ID")]
    Get {
        #[arg(help = "ID do assinante")]
        id: String,
    },
    #[command(about = "Listar assinantes")]
    List {
        #[arg(long, default_value = "1", help = "Número da página")]
        page: i32,
        #[arg(long, default_value = "20", help = "Itens por página")]
        per_page: i32,
    },
    #[command(about = "Alterar dados cadastrais do assinante")]
    UpdateProfile {
        id: String,
        #[arg(long, help = "Novo nome")]
        name: Option<String>,
        #[arg(long, help = "Novo e-mail")]
        email: Option<String>,
        #[arg(long, help = "Novo CPF/CNPJ")]
        tax_id: Option<String>,
    },
    #[command(about = "Alterar dados de pagamento do assinante")]
    UpdatePayment {
        id: String,
        #[arg(long, help = "Número do novo cartão")]
        card_number: String,
        #[arg(long, help = "Mês de validade do novo cartão")]
        card_exp_month: i32,
        #[arg(long, help = "Ano de validade do novo cartão")]
        card_exp_year: i32,
        #[arg(long, help = "CVV do novo cartão")]
        card_cvv: String,
        #[arg(long, help = "Nome do titular do novo cartão")]
        card_holder_name: String,
        #[arg(long, help = "CPF/CNPJ do titular do novo cartão")]
        card_holder_tax_id: String,
    },
}

#[derive(Subcommand)]
pub enum SubscriptionsAction {
    #[command(about = "Criar assinatura (vincular plano a um assinante)")]
    Create {
        #[arg(long, help = "ID do plano contratado")]
        plan_id: String,
        #[arg(long, help = "ID do assinante")]
        subscriber_id: String,
        #[arg(
            long,
            help = "Data de início da assinatura (ISO 8601, ex: 2026-08-01T00:00:00-03:00)"
        )]
        start_at: Option<String>,
    },
    #[command(about = "Consultar assinatura pelo ID")]
    Get {
        #[arg(help = "ID da assinatura PagBank")]
        id: String,
    },
    #[command(about = "Listar assinaturas")]
    List {
        #[arg(long, help = "Filtrar por status (ACTIVE, CANCELED, SUSPENDED, etc.)")]
        status: Option<String>,
        #[arg(long, default_value = "1", help = "Número da página")]
        page: i32,
        #[arg(long, default_value = "20", help = "Itens por página")]
        per_page: i32,
    },
    #[command(about = "Alterar assinatura (ex: trocar de plano)")]
    Update {
        id: String,
        #[arg(long, help = "ID do novo plano")]
        plan_id: Option<String>,
    },
    #[command(about = "Cancelar assinatura")]
    Cancel {
        #[arg(help = "ID da assinatura a ser cancelada")]
        id: String,
    },
    #[command(about = "Suspender assinatura temporariamente")]
    Suspend {
        #[arg(help = "ID da assinatura a ser suspensa")]
        id: String,
    },
    #[command(about = "Reativar assinatura suspensa")]
    Activate {
        #[arg(help = "ID para ativar")]
        id: String,
    },
    #[command(about = "Listar faturas geradas pela assinatura")]
    Invoices {
        #[arg(help = "ID da assinatura para listar faturas")]
        id: String,
    },
    #[command(about = "Remover cupons de desconto de uma assinatura")]
    DeleteCoupons {
        #[arg(help = "ID da assinatura para remover cupons")]
        id: String,
    },
}

#[derive(Subcommand)]
pub enum CouponsAction {
    #[command(about = "Criar cupom de desconto")]
    Create {
        #[arg(long, help = "Nome do cupom (ex: 'DESCONTO10')")]
        name: String,
        #[arg(long, help = "Tipo do desconto: PERCENTAGE ou FIXED")]
        discount_type: String,
        #[arg(long, help = "Valor do desconto (percentual ou centavos)")]
        discount_value: i64,
        #[arg(long, help = "Descrição do cupom")]
        description: Option<String>,
        #[arg(long, help = "Identificador do cupom no seu sistema")]
        reference_id: Option<String>,
        #[arg(long, help = "Limite de usos do cupom (deixe vazio para ilimitado)")]
        limit: Option<i64>,
    },
    #[command(about = "Consultar cupom pelo ID")]
    Get {
        #[arg(help = "ID do cupom PagBank")]
        id: String,
    },
    #[command(about = "Listar cupons cadastrados")]
    List {
        #[arg(long, default_value = "1", help = "Número da página")]
        page: i32,
        #[arg(long, default_value = "20", help = "Itens por página")]
        per_page: i32,
    },
    #[command(about = "Ativar cupom")]
    Activate {
        #[arg(help = "ID para ativar")]
        id: String,
    },
    #[command(about = "Inativar cupom")]
    Deactivate {
        #[arg(help = "ID do cupom a ser inativado")]
        id: String,
    },
}

#[derive(Subcommand)]
pub enum InvoicesAction {
    #[command(about = "Consultar fatura pelo ID")]
    Get {
        #[arg(help = "ID da fatura PagBank")]
        id: String,
    },
    #[command(about = "Listar pagamentos de uma fatura")]
    Payments {
        #[arg(help = "ID da fatura para listar pagamentos")]
        invoice_id: String,
    },
    #[command(about = "Criar estorno de um pagamento")]
    Refund {
        #[arg(help = "ID do pagamento a ser estornado")]
        payment_id: String,
        #[arg(long, help = "Valor do estorno em centavos (padrão: valor total)")]
        amount: Option<i64>,
    },
    #[command(about = "Listar estornos de um pagamento")]
    ListRefunds {
        #[arg(help = "ID do pagamento para listar estornos")]
        payment_id: String,
    },
    #[command(about = "Consultar um estorno pelo ID")]
    GetRefund {
        #[arg(help = "ID do estorno (ex: REFU_XXXX)")]
        refund_id: String,
    },
    #[command(about = "Consultar pagamento recorrente pelo ID")]
    GetPayment {
        #[arg(help = "ID do pagamento recorrente")]
        payment_id: String,
    },
    #[command(about = "Listar todos os pagamentos (recorrência) com filtros")]
    ListPayments {
        #[arg(
            long,
            help = "Filtrar por status: APPROVED, DENIED, IN_ANALYSIS, PENDING, REFUNDED, UNPAID"
        )]
        status: Option<String>,
        #[arg(long, default_value = "0", help = "Número da página (offset)")]
        offset: i32,
        #[arg(long, default_value = "100", help = "Itens por página")]
        limit: i32,
        #[arg(long, help = "Data de início (YYYY-MM-DD)")]
        created_at_start: Option<String>,
        #[arg(long, help = "Data de fim (YYYY-MM-DD)")]
        created_at_end: Option<String>,
        #[arg(long, help = "Forma de pagamento: BOLETO, CREDIT_CARD")]
        payment_method: Option<String>,
    },
    #[command(about = "Listar estornos do vendedor (recorrência)")]
    ListSellerRefunds {
        #[arg(long, default_value = "0", help = "Número da página (offset)")]
        offset: i32,
        #[arg(long, default_value = "100", help = "Itens por página")]
        limit: i32,
    },
}

#[derive(Subcommand)]
pub enum ClubPagAction {
    #[command(about = "Consultar configurações do ClubPag")]
    Settings,
    #[command(about = "Atualizar configurações do ClubPag")]
    UpdateSettings {
        #[arg(long, help = "Ativar ou desativar o ClubPag")]
        enabled: bool,
    },
    #[command(about = "Identificar uma compra no ClubPag")]
    Purchase {
        #[arg(long, help = "ID do pedido associado")]
        order_id: String,
        #[arg(long, help = "Valor da compra em centavos")]
        amount: i64,
    },
    #[command(about = "Listar benefícios disponíveis")]
    Benefits,
    #[command(about = "Resgatar um benefício")]
    Redeem {
        #[arg(long, help = "ID do benefício a ser resgatado")]
        benefit_id: String,
        #[arg(long, help = "Valor a resgatar em centavos (se aplicável)")]
        amount: Option<i64>,
    },
    #[command(about = "Ver detalhes do cashback")]
    Cashback,
    #[command(about = "Listar cupons ClubPag")]
    Coupons,
}

#[derive(Subcommand)]
pub enum PreferencesAction {
    #[command(about = "Consultar preferências de notificação")]
    Get,
    #[command(about = "Atualizar preferências de notificação (JSON)")]
    Update {
        #[arg(help = "JSON com as configurações de notificação")]
        body: String,
    },
    #[command(about = "Consultar chave de criptografia (recorrência)")]
    EncryptionKeyGet,
    #[command(about = "Criar chave de criptografia (recorrência)")]
    EncryptionKeyCreate {
        #[arg(help = "JSON com os dados da chave de criptografia")]
        body: String,
    },
}

#[derive(Subcommand)]
pub enum RetriesAction {
    #[command(about = "Consultar configuração de retentativa pelo ID")]
    Get {
        #[arg(help = "ID da retentativa")]
        id: String,
    },
    #[command(about = "Alterar configuração de retentativa")]
    Update {
        #[arg(help = "ID da retentativa")]
        id: String,
        #[arg(help = "JSON com as novas configurações")]
        body: String,
    },
    #[command(about = "Disparar retentativa manual de cobrança de assinatura")]
    ManualRetry {
        #[arg(help = "ID da assinatura (SUBS_XXXX)")]
        subs_id: String,
    },
}

#[derive(Subcommand)]
pub enum WebhooksAction {
    #[command(about = "Verificar assinatura SHA-256 (modelo antigo) de um webhook")]
    Verify {
        #[arg(long, help = "Token do webhook (configurado no painel PagBank)")]
        token: String,
        #[arg(
            long,
            help = "Assinatura SHA-256 recebida no header x-authenticity-token"
        )]
        signature: String,
        #[arg(help = "Arquivo contendo o payload bruto do webhook (ou ler da stdin)")]
        payload_file: Option<String>,
    },
    #[command(about = "Verificar assinatura ECDSA (x-payload-signature) de um webhook")]
    VerifyEcdsa {
        #[arg(
            long,
            help = "Chave pública do tipo webhook (Base64 X.509 ou PEM) obtida em 'pb keys get webhook'"
        )]
        public_key: String,
        #[arg(
            long,
            value_delimiter = ',',
            help = "Assinatura(s) Base64 do header x-payload-signature (separe múltiplas por vírgula)"
        )]
        signature: Vec<String>,
        #[arg(help = "Arquivo contendo o payload bruto do webhook (ou ler da stdin)")]
        payload_file: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ChargebacksAction {
    #[command(about = "Consultar chargeback pelo ID")]
    Get {
        #[arg(help = "ID do chargeback (ex: CBKS_XXXX)")]
        id: String,
    },
    #[command(about = "Enviar defesa (PDF) para um chargeback")]
    Dispute {
        #[arg(help = "ID do chargeback a ser disputado")]
        id: String,
        #[arg(
            long,
            help = "Caminho do arquivo PDF de evidência (máx. 4 MB e 18 páginas)"
        )]
        file: String,
    },
    #[command(about = "Consultar uma disputa de chargeback")]
    GetDispute {
        #[arg(help = "ID do chargeback")]
        chargeback_id: String,
        #[arg(help = "ID da disputa (ex: DISP_XXXX)")]
        dispute_id: String,
    },
}

#[derive(Subcommand)]
pub enum NotificationsAction {
    #[command(about = "Criar preferência de notificação (webhook)")]
    Create {
        #[arg(
            long,
            value_delimiter = ',',
            help = "Eventos separados por vírgula: CHARGEBACK, ENROLLMENT, CANCELLATION, ORDER.CHARGE"
        )]
        events: Vec<String>,
        #[arg(long, help = "URL de destino do webhook")]
        target: String,
    },
    #[command(about = "Consultar preferência de notificação pelo ID")]
    Get {
        #[arg(help = "ID da preferência (ex: PREF_XXXX)")]
        id: String,
    },
    #[command(about = "Listar todas as preferências de notificação")]
    List,
    #[command(about = "Alterar uma preferência de notificação")]
    Update {
        #[arg(help = "ID da preferência (ex: PREF_XXXX)")]
        id: String,
        #[arg(
            long,
            value_delimiter = ',',
            help = "Novos eventos separados por vírgula (omita para manter)"
        )]
        events: Vec<String>,
        #[arg(long, help = "Nova URL de destino (omita para manter)")]
        target: Option<String>,
    },
    #[command(about = "Excluir uma preferência de notificação")]
    Delete {
        #[arg(help = "ID da preferência (ex: PREF_XXXX)")]
        id: String,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum TransfersAction {
    #[command(about = "Criar transferência P2P ou PIX")]
    Create {
        #[arg(long, help = "Valor em centavos (ex: 150099 = R$ 1.500,99)")]
        amount: i64,
        #[arg(
            long,
            default_value = "P2P",
            value_parser = ["P2P", "PIX"],
            help = "Tipo da transferência: P2P (conta PagBank) ou PIX (outra instituição)"
        )]
        r#type: String,
        #[arg(long, help = "Descrição da transferência (até 72 caracteres)")]
        description: Option<String>,
        #[arg(
            long,
            help = "Identificador próprio da transferência (até 64 caracteres)"
        )]
        reference_id: Option<String>,
        #[arg(long, help = "URL que receberá a notificação da transferência")]
        notification_url: String,
        #[arg(
            long,
            help = "Agência da conta de destino (P2P ou PIX por dados bancários)"
        )]
        bank_branch: Option<String>,
        #[arg(long, help = "Número da conta de destino, com dígito e sem hífen")]
        account_number: Option<String>,
        #[arg(long, help = "ID da conta PagBank de destino (P2P)")]
        account_id: Option<String>,
        #[arg(long, help = "E-mail do recebedor PagBank (P2P)")]
        email: Option<String>,
        #[arg(long, help = "Chave PIX de destino (PIX)")]
        pix_key: Option<String>,
        #[arg(long, help = "Nome do recebedor PIX")]
        pix_name: Option<String>,
        #[arg(long, help = "CPF/CNPJ do recebedor PIX")]
        pix_tax_id: Option<String>,
        #[arg(long, help = "ISPB do banco do recebedor (PIX por dados bancários)")]
        bank_ispb: Option<String>,
        #[arg(
            long,
            value_parser = ["CC", "PP", "PG", "CS"],
            help = "Tipo da conta de destino (PIX por dados bancários)"
        )]
        account_type: Option<String>,
    },
    #[command(about = "Consultar transferência pelo ID")]
    Get {
        #[arg(help = "ID da transferência (ex: TRAN_XXXX)")]
        id: String,
    },
    #[command(about = "Listar transferências por cliente ou período")]
    List {
        #[arg(long, help = "Identificador próprio informado na criação")]
        reference_id: Option<String>,
        #[arg(long, help = "Data inicial (YYYY-MM-DD)")]
        start_date: Option<String>,
        #[arg(long, help = "Data final (YYYY-MM-DD)")]
        end_date: Option<String>,
        #[arg(long, help = "Hash da próxima página retornado na consulta anterior")]
        hash: Option<String>,
        #[arg(long, help = "Quantidade de itens por página (máx. 20)")]
        size: Option<i32>,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum EdiMovementType {
    Transactional,
    Financial,
    Cashouts,
    Balances,
}

impl EdiMovementType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EdiMovementType::Transactional => "transactional",
            EdiMovementType::Financial => "financial",
            EdiMovementType::Cashouts => "cashouts",
            EdiMovementType::Balances => "balances",
        }
    }
}

#[derive(Subcommand)]
pub enum EdiAction {
    #[command(about = "Consultar movimentos de um dia no extrato EDI")]
    Movements {
        #[arg(
            long,
            value_enum,
            default_value = "transactional",
            help = "Tipo de movimento: transactional, financial, cashouts ou balances"
        )]
        r#type: EdiMovementType,
        #[arg(long, help = "Data do movimento (YYYY-MM-DD, sempre D-1 ou anterior)")]
        date: String,
        #[arg(long, default_value = "1", help = "Número da página")]
        page: i32,
        #[arg(long, default_value = "1000", help = "Itens por página (máx. 1000)")]
        page_size: i32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_chargebacks_dispute() {
        let cli = Cli::try_parse_from([
            "pb",
            "chargebacks",
            "dispute",
            "CBKS_1",
            "--file",
            "defesa.pdf",
        ])
        .unwrap();
        match cli.command {
            Commands::Chargebacks {
                action: ChargebacksAction::Dispute { id, file },
            } => {
                assert_eq!(id, "CBKS_1");
                assert_eq!(file, "defesa.pdf");
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_notifications_create_events() {
        let cli = Cli::try_parse_from([
            "pb",
            "notifications",
            "create",
            "--events",
            "CHARGEBACK,ORDER.CHARGE",
            "--target",
            "https://meusite.com/notificacoes",
        ])
        .unwrap();
        match cli.command {
            Commands::Notifications {
                action: NotificationsAction::Create { events, target },
            } => {
                assert_eq!(events, vec!["CHARGEBACK", "ORDER.CHARGE"]);
                assert_eq!(target, "https://meusite.com/notificacoes");
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_transfers_create_pix() {
        let cli = Cli::try_parse_from([
            "pb",
            "transfers",
            "create",
            "--amount",
            "150099",
            "--type",
            "PIX",
            "--pix-key",
            "chave@pix.com",
            "--notification-url",
            "https://meusite.com/webhook",
        ])
        .unwrap();
        match cli.command {
            Commands::Transfers {
                action: TransfersAction::Create { amount, r#type, .. },
            } => {
                assert_eq!(amount, 150099);
                assert_eq!(r#type, "PIX");
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_edi_movements_defaults() {
        let cli = Cli::try_parse_from(["pb", "edi", "movements", "--date", "2026-11-06"]).unwrap();
        match cli.command {
            Commands::Edi {
                action:
                    EdiAction::Movements {
                        r#type,
                        date,
                        page,
                        page_size,
                    },
            } => {
                assert_eq!(r#type.as_str(), "transactional");
                assert_eq!(date, "2026-11-06");
                assert_eq!(page, 1);
                assert_eq!(page_size, 1000);
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_invoices_get_refund() {
        let cli = Cli::try_parse_from(["pb", "invoices", "get-refund", "REFU_1"]).unwrap();
        match cli.command {
            Commands::Invoices {
                action: InvoicesAction::GetRefund { refund_id },
            } => assert_eq!(refund_id, "REFU_1"),
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_orders_charge() {
        let cli = Cli::try_parse_from(["pb", "orders", "charge", "CHAR_1"]).unwrap();
        match cli.command {
            Commands::Orders {
                action: OrdersAction::Charge { charge_id },
            } => assert_eq!(charge_id, "CHAR_1"),
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_orders_capture_with_amount() {
        let cli =
            Cli::try_parse_from(["pb", "orders", "capture", "CHAR_1", "--amount", "500"]).unwrap();
        match cli.command {
            Commands::Orders {
                action: OrdersAction::Capture { charge_id, amount },
            } => {
                assert_eq!(charge_id, "CHAR_1");
                assert_eq!(amount, Some(500));
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_orders_cancel_without_amount() {
        let cli = Cli::try_parse_from(["pb", "orders", "cancel", "CHAR_1"]).unwrap();
        match cli.command {
            Commands::Orders {
                action: OrdersAction::Cancel { charge_id, amount },
            } => {
                assert_eq!(charge_id, "CHAR_1");
                assert_eq!(amount, None);
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_orders_create_pagbank() {
        let cli = Cli::try_parse_from([
            "pb",
            "orders",
            "create",
            "--customer-name",
            "Jose Silva",
            "--customer-email",
            "jose@test.com",
            "--customer-tax-id",
            "12345678909",
            "--item",
            "Produto",
            "--item-amount",
            "130",
            "--method",
            "pagbank",
        ])
        .unwrap();
        match cli.command {
            Commands::Orders {
                action: OrdersAction::Create { method, .. },
            } => assert_eq!(method, "pagbank"),
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_orders_create_pix_biometria() {
        let cli = Cli::try_parse_from([
            "pb",
            "orders",
            "create",
            "--customer-name",
            "Jose Silva",
            "--customer-email",
            "jose@test.com",
            "--customer-tax-id",
            "12345678909",
            "--item",
            "Produto",
            "--item-amount",
            "100",
            "--method",
            "pix",
            "--pix-expiration",
            "2026-12-31T23:59:59-03:00",
            "--pix-enrollment-id",
            "ENRO_xxx",
            "--pix-user-tax-id",
            "76109277673",
        ])
        .unwrap();
        match cli.command {
            Commands::Orders {
                action:
                    OrdersAction::Create {
                        pix_expiration,
                        pix_enrollment_id,
                        pix_user_tax_id,
                        ..
                    },
            } => {
                assert_eq!(pix_expiration.as_deref(), Some("2026-12-31T23:59:59-03:00"));
                assert_eq!(pix_enrollment_id.as_deref(), Some("ENRO_xxx"));
                assert_eq!(pix_user_tax_id.as_deref(), Some("76109277673"));
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_orders_card_store_encrypted() {
        let cli = Cli::try_parse_from([
            "pb",
            "orders",
            "card-store",
            "--encrypted",
            "criptograma",
            "--holder-name",
            "Jose da Silva",
        ])
        .unwrap();
        match cli.command {
            Commands::Orders {
                action:
                    OrdersAction::CardStore {
                        encrypted,
                        number,
                        holder_name,
                        ..
                    },
            } => {
                assert_eq!(encrypted.as_deref(), Some("criptograma"));
                assert!(number.is_none());
                assert_eq!(holder_name.as_deref(), Some("Jose da Silva"));
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_checkouts_create() {
        let cli = Cli::try_parse_from([
            "pb",
            "checkouts",
            "create",
            "--item",
            "Produto",
            "--item-amount",
            "500",
            "--payment-methods",
            "PIX,BOLETO",
            "--shipping-type",
            "FIXED",
            "--shipping-amount",
            "200",
        ])
        .unwrap();
        match cli.command {
            Commands::Checkouts {
                action:
                    CheckoutsAction::Create {
                        item,
                        item_amount,
                        payment_methods,
                        shipping_type,
                        shipping_amount,
                        ..
                    },
            } => {
                assert_eq!(item, "Produto");
                assert_eq!(item_amount, 500);
                assert_eq!(payment_methods.as_deref(), Some("PIX,BOLETO"));
                assert_eq!(shipping_type.as_deref(), Some("FIXED"));
                assert_eq!(shipping_amount, Some(200));
            }
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_keys_get_type() {
        let cli = Cli::try_parse_from(["pb", "keys", "get", "webhook"]).unwrap();
        match cli.command {
            Commands::Keys {
                action: KeysAction::Get { r#type },
            } => assert_eq!(r#type, "webhook"),
            _ => panic!("comando inesperado"),
        }
    }

    #[test]
    fn parse_webhooks_verify_ecdsa_multiple_signatures() {
        let cli = Cli::try_parse_from([
            "pb",
            "webhooks",
            "verify-ecdsa",
            "--public-key",
            "chave",
            "--signature",
            "assinatura1,assinatura2",
            "payload.json",
        ])
        .unwrap();
        match cli.command {
            Commands::Webhooks {
                action:
                    WebhooksAction::VerifyEcdsa {
                        public_key,
                        signature,
                        payload_file,
                    },
            } => {
                assert_eq!(public_key, "chave");
                assert_eq!(signature, vec!["assinatura1", "assinatura2"]);
                assert_eq!(payload_file.as_deref(), Some("payload.json"));
            }
            _ => panic!("comando inesperado"),
        }
    }
}
