use pagbank_sdk::PagBankError;

pub fn translate(err: &PagBankError) -> String {
    match err {
        PagBankError::Api {
            status,
            code,
            message,
        } => {
            let friendly = api_message(status, code, message);
            format!("[{}] {friendly}", status)
        }
        PagBankError::ApiRaw { status, body } => {
            let friendly = api_raw_message(status, body);
            format!("[{}] {friendly}", status)
        }
        PagBankError::Network(_) => {
            "erro de rede: verifique sua conexão com a internet".to_string()
        }
        PagBankError::Serialization(_) => "erro interno ao processar a resposta da API".to_string(),
        PagBankError::Url(_) => "URL inválida na requisição".to_string(),
        PagBankError::NoToken => {
            "token de autenticação não configurado. Use 'pb auth login --token <TOKEN>'".to_string()
        }
        PagBankError::NoRecurringToken => {
            "token de recorrência não configurado. Configure 'recurring_token' no config.toml"
                .to_string()
        }
        PagBankError::NoTransferToken => {
            "token de transferência não configurado. Use 'pb config set transfer_token <TOKEN>'"
                .to_string()
        }
        PagBankError::NoEdiCredentials => {
            "credenciais EDI não configuradas. Use 'pb config set edi_user <NÚMERO>' e 'pb config set edi_token <TOKEN>'"
                .to_string()
        }
        PagBankError::InvalidIdempotencyKey(_) => format!("{}", err),
        PagBankError::Auth(msg) => format!("erro de autenticação: {msg}"),
        PagBankError::Other(msg) => msg.clone(),
    }
}

fn api_message(status: &u16, code: &str, message: &str) -> String {
    let friendly = translate_description(message);
    if friendly != message {
        return friendly;
    }

    if let Some((param, detail)) = api_detail(message) {
        return match param {
            Some(p) => format!("parâmetro '{p}': {detail}"),
            None => detail,
        };
    }

    if let Some(msg) = match code {
        "40001" => Some("campo obrigatório não informado. Verifique se todos os campos obrigatórios foram preenchidos"),
        "40002" => Some("formato inválido. Verifique o formato dos dados enviados"),
        "42001" => Some("conta já existe no PagBank. Use a API Connect (OAuth2) para solicitar permissão de acesso"),
        "42002" => Some("criação de conta iniciada por outro canal. O usuário precisa acessar o e-mail para finalizar"),
        _ => None,
    } {
        return msg.to_string();
    }

    match *status {
        401 => {
            "token inválido. Use 'pb auth login --token <TOKEN>' com um token válido".to_string()
        }
        403 => "sem permissão para acessar este recurso na sua conta PagBank".to_string(),
        404 => "recurso não encontrado. Verifique o ID informado".to_string(),
        422 => "dados inválidos. Verifique os campos enviados".to_string(),
        429 => "muitas requisições. Aguarde alguns segundos e tente novamente".to_string(),
        500..=599 => "erro interno do PagBank. Tente novamente mais tarde".to_string(),
        _ => message.to_string(),
    }
}

fn api_raw_message(status: &u16, body: &str) -> String {
    match status {
        401 => "token inválido ou não autorizado".to_string(),
        403 => "sem permissão para acessar este recurso".to_string(),
        404 => "recurso não encontrado".to_string(),
        429 => "muitas requisições. Aguarde alguns segundos".to_string(),
        500..=599 => "erro interno do PagBank. Tente novamente".to_string(),
        _ => format!("erro inesperado: {body}"),
    }
}

fn api_detail(message: &str) -> Option<(Option<String>, String)> {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(message) {
        if let Some(errors) = json.get("error_messages").and_then(|v| v.as_array()) {
            for e in errors {
                let desc = e.get("description").and_then(|v| v.as_str());
                let param = e.get("parameter_name").and_then(|v| v.as_str());
                if let Some(d) = desc {
                    return Some((param.map(String::from), translate_description(d)));
                }
            }
        }
    }
    None
}

fn split_flat(desc: &str) -> (&str, &str) {
    if desc.starts_with('{') {
        return ("", desc);
    }
    let parts: Vec<&str> = desc.splitn(2, ": ").collect();
    if parts.len() == 2 {
        (parts[0].trim(), parts[1].trim())
    } else {
        ("", desc)
    }
}

fn translate_description(desc: &str) -> String {
    let (param, description) = split_flat(desc);

    if description.contains("must have at least 1 element") {
        return if param.is_empty() {
            "é necessário informar ao menos 1 item".to_string()
        } else {
            format!("é necessário informar ao menos 1 item em '{param}'")
        };
    }

    if description.contains("Invalid credential") || description.contains("Review AUTHORIZATION") {
        return "token inválido. Use 'pb auth login --token <TOKEN>' com um token válido"
            .to_string();
    }

    if description.contains("No known parameter was given")
        || description.contains("Invalid search parameters")
    {
        let example = "Exemplo: pb orders list --charge-id CHAR_XXXX".to_string();
        let base = if param.is_empty() {
            "nenhum parâmetro de busca informado".to_string()
        } else {
            format!("parâmetro '{param}': nenhum parâmetro de busca informado")
        };
        return format!("{base}\n{example}");
    }

    if description.contains("not authorized") || description.contains("explicit deny") {
        return "token sem permissão para este recurso na sua conta PagBank".to_string();
    }

    if description.contains("not found") {
        return "recurso não encontrado. Verifique o ID informado".to_string();
    }

    if description.contains("rate limit") || description.contains("too many requests") {
        return "muitas requisições. Aguarde alguns segundos e tente novamente".to_string();
    }

    desc.to_string()
}

pub fn validate_order_create(
    method: &str,
    qr_amount: Option<i64>,
    card: Option<&crate::validators::CardInfo>,
    card_encrypted: Option<&str>,
) -> Result<(), String> {
    match method.to_lowercase().as_str() {
        "pix" => {
            if qr_amount.is_some() {
                return Err(
                    "--qr-amount é exclusivo do método pagbank; para PIX use --pix-expiration"
                        .to_string(),
                );
            }
            Ok(())
        }
        "pagbank" => {
            if let Some(qa) = qr_amount {
                crate::validators::validate_amount(qa, "qr_amount")?;
            }
            Ok(())
        }
        "credit_card" | "debit_card" => {
            if card.is_some() && card_encrypted.is_some() {
                return Err(
                    "informe apenas um: dados abertos do cartão (--card-number) ou --card-encrypted"
                        .to_string(),
                );
            }
            if let Some(encrypted) = card_encrypted {
                if encrypted.trim().is_empty() {
                    return Err("--card-encrypted não pode ser vazio".to_string());
                }
                return Ok(());
            }
            match card {
                Some(card) => crate::validators::validate_card(card),
                None => Err(
                    "dados do cartão não informados. Use --card-number (PCI) ou --card-encrypted"
                        .to_string(),
                ),
            }
        }
        _ => Err(format!(
            "método de pagamento inválido: {method}. Use pix, pagbank, credit_card ou debit_card"
        )),
    }
}

pub fn validate_pix_jsr_pair(
    enrollment_id: &Option<String>,
    user_tax_id: &Option<String>,
) -> Result<(), String> {
    match (enrollment_id, user_tax_id) {
        (Some(_), Some(_)) | (None, None) => Ok(()),
        _ => Err("Pix Biometria exige --pix-enrollment-id e --pix-user-tax-id juntos".to_string()),
    }
}

pub fn validate_card_store(
    encrypted: &Option<String>,
    number: &Option<String>,
    exp_month: Option<i32>,
    exp_year: Option<i32>,
    security_code: &Option<String>,
) -> Result<(), String> {
    match (encrypted, number) {
        (Some(_), Some(_)) => {
            Err("informe apenas um: --encrypted (sem PCI) ou --number (PCI)".to_string())
        }
        (None, None) => Err("informe --encrypted (sem PCI) ou --number (PCI)".to_string()),
        (Some(encrypted), None) => {
            if encrypted.trim().is_empty() {
                return Err("--encrypted não pode ser vazio".to_string());
            }
            Ok(())
        }
        (None, Some(number)) => crate::validators::validate_card(&crate::validators::CardInfo {
            number,
            exp_month,
            exp_year,
            cvv: security_code.as_deref(),
        }),
    }
}

pub fn normalize_key_type(key_type: &str) -> Result<&'static str, String> {
    match key_type.to_lowercase().as_str() {
        "card" => Ok("card"),
        "webhook" => Ok("webhook"),
        _ => Err(format!(
            "tipo de chave inválido: {key_type}. Use 'card' (criptografia/3DS) ou 'webhook' (notificações)"
        )),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn validate_checkout_create(
    customer_modifiable: Option<bool>,
    customer_name: &Option<String>,
    customer_email: &Option<String>,
    customer_tax_id: &Option<String>,
    shipping_type: &Option<String>,
    shipping_amount: Option<i64>,
    payment_methods: &Option<String>,
) -> Result<(), String> {
    let missing_customer = customer_name.as_deref().unwrap_or("").trim().is_empty()
        || customer_email.as_deref().unwrap_or("").trim().is_empty()
        || customer_tax_id.as_deref().unwrap_or("").trim().is_empty();
    if customer_modifiable == Some(false) && missing_customer {
        return Err(
            "--customer-modifiable false exige --customer-name, --customer-email e --customer-tax-id"
                .to_string(),
        );
    }
    if let Some(email) = customer_email {
        crate::validators::validate_email(email)?;
    }
    if let Some(tax_id) = customer_tax_id {
        crate::validators::validate_tax_id(tax_id)?;
    }
    if let Some(shipping_type) = shipping_type {
        match shipping_type.as_str() {
            "FIXED" => match shipping_amount {
                Some(value) => crate::validators::validate_amount(value, "shipping_amount")?,
                None => {
                    return Err("--shipping-type FIXED exige --shipping-amount".to_string());
                }
            },
            "FREE" | "CALCULATE" => {}
            other => return Err(format!("tipo de frete inválido: {other}")),
        }
    }
    if let Some(methods) = payment_methods {
        for method in methods.split(',').map(str::trim).filter(|m| !m.is_empty()) {
            if !matches!(
                method.to_uppercase().as_str(),
                "CREDIT_CARD" | "DEBIT_CARD" | "BOLETO" | "PIX"
            ) {
                return Err(format!(
                    "método de pagamento inválido: {method}. Use CREDIT_CARD, DEBIT_CARD, BOLETO ou PIX"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_400_qr_codes() {
        let err = PagBankError::Api {
            status: 400,
            code: "40002".to_string(),
            message: "qr_codes: must have at least 1 element".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("qr_codes"));
    }

    #[test]
    fn translate_400_qr_codes_raw_json() {
        let err = PagBankError::Api {
            status: 400,
            code: "40002".to_string(),
            message: "qr_codes: must have at least 1 element".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("qr_codes"));
    }

    #[test]
    fn translate_403_message() {
        let err = PagBankError::Api {
            status: 403,
            code: "ACCESS_DENIED".to_string(),
            message: "User is not authorized to access this resource with an explicit deny in an identity-based policy".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("sem permissão"));
    }

    #[test]
    fn translate_401() {
        let err = PagBankError::Api {
            status: 401,
            code: "UNAUTHORIZED".to_string(),
            message: "invalid token".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("token inválido"));
    }

    #[test]
    fn translate_403() {
        let err = PagBankError::Api {
            status: 403,
            code: "FORBIDDEN".to_string(),
            message: "denied".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("sem permissão"));
    }

    #[test]
    fn translate_404() {
        let err = PagBankError::Api {
            status: 404,
            code: "NOT_FOUND".to_string(),
            message: "order not found".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("não encontrado"));
    }

    #[test]
    fn translate_429() {
        let err = PagBankError::Api {
            status: 429,
            code: "RATE_LIMIT".to_string(),
            message: "too many".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("muitas requisições"));
    }

    #[test]
    fn translate_500() {
        let err = PagBankError::Api {
            status: 500,
            code: "INTERNAL".to_string(),
            message: "server error".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("erro interno do PagBank"));
    }

    #[test]
    fn translate_no_token() {
        let err = PagBankError::NoToken;
        let msg = translate(&err);
        assert!(msg.contains("auth login"));
    }

    #[test]
    fn translate_no_transfer_token() {
        let msg = translate(&PagBankError::NoTransferToken);
        assert!(msg.contains("transfer_token"));
    }

    #[test]
    fn translate_no_edi_credentials() {
        let msg = translate(&PagBankError::NoEdiCredentials);
        assert!(msg.contains("edi_user"));
        assert!(msg.contains("edi_token"));
    }

    #[test]
    fn translate_api_raw_401() {
        let err = PagBankError::ApiRaw {
            status: 401,
            body: "unauthorized".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("token inválido"));
    }

    #[test]
    fn translate_account_code_40001() {
        let err = PagBankError::Api {
            status: 400,
            code: "40001".to_string(),
            message: "required".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("campo obrigatório"));
    }

    #[test]
    fn translate_account_code_42001() {
        let err = PagBankError::Api {
            status: 400,
            code: "42001".to_string(),
            message: "account exists".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("já existe"));
        assert!(msg.contains("Connect"));
    }

    #[test]
    fn translate_account_code_42002() {
        let err = PagBankError::Api {
            status: 400,
            code: "42002".to_string(),
            message: "another channel".to_string(),
        };
        let msg = translate(&err);
        assert!(msg.contains("e-mail"));
    }

    #[test]
    fn validate_order_create_pix_without_qr() {
        let result = validate_order_create("pix", None, None, None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_order_create_pix_rejects_qr_amount() {
        let result = validate_order_create("pix", Some(100), None, None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("qr-amount"));
    }

    #[test]
    fn validate_order_create_pagbank_without_amount() {
        let result = validate_order_create("pagbank", None, None, None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_order_create_pagbank_with_amount() {
        let result = validate_order_create("pagbank", Some(130), None, None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_order_create_pagbank_with_invalid_amount() {
        let result = validate_order_create("pagbank", Some(0), None, None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("qr_amount"));
    }

    #[test]
    fn validate_order_create_credit_card() {
        let card = crate::validators::CardInfo {
            number: "4242424242424242",
            exp_month: Some(12),
            exp_year: Some(2027),
            cvv: Some("123"),
        };
        let result = validate_order_create("credit_card", None, Some(&card), None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_order_create_credit_card_invalid() {
        let card = crate::validators::CardInfo {
            number: "4242424242424241",
            exp_month: Some(12),
            exp_year: Some(2027),
            cvv: Some("123"),
        };
        let result = validate_order_create("credit_card", None, Some(&card), None);
        assert!(result.is_err());
    }

    #[test]
    fn validate_order_create_credit_card_encrypted() {
        let result = validate_order_create("credit_card", None, None, Some("criptograma"));
        assert!(result.is_ok());
    }

    #[test]
    fn validate_order_create_credit_card_encrypted_and_open() {
        let card = crate::validators::CardInfo {
            number: "4242424242424242",
            exp_month: Some(12),
            exp_year: Some(2027),
            cvv: Some("123"),
        };
        let result = validate_order_create("credit_card", None, Some(&card), Some("criptograma"));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("apenas um"));
    }

    #[test]
    fn validate_order_create_credit_card_without_data() {
        let result = validate_order_create("credit_card", None, None, None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("dados do cartão"));
    }

    #[test]
    fn validate_order_create_invalid_method() {
        let result = validate_order_create("boleto", None, None, None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("método"));
    }

    #[test]
    fn validate_pix_jsr_pair_both() {
        let result = validate_pix_jsr_pair(
            &Some("ENRO_1".to_string()),
            &Some("76109277673".to_string()),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn validate_pix_jsr_pair_none() {
        let result = validate_pix_jsr_pair(&None, &None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_pix_jsr_pair_incomplete() {
        let result = validate_pix_jsr_pair(&Some("ENRO_1".to_string()), &None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("juntos"));
    }

    #[test]
    fn validate_card_store_encrypted() {
        let result =
            validate_card_store(&Some("criptograma".to_string()), &None, None, None, &None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_card_store_open_card() {
        let result = validate_card_store(
            &None,
            &Some("4242424242424242".to_string()),
            Some(12),
            Some(2027),
            &Some("123".to_string()),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn validate_card_store_missing_data() {
        let result = validate_card_store(&None, &None, None, None, &None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("--encrypted"));
    }

    #[test]
    fn validate_card_store_both_forms() {
        let result = validate_card_store(
            &Some("criptograma".to_string()),
            &Some("4242424242424242".to_string()),
            Some(12),
            Some(2027),
            &Some("123".to_string()),
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("apenas um"));
    }

    #[test]
    fn validate_checkout_create_minimal() {
        let result = validate_checkout_create(None, &None, &None, &None, &None, None, &None);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_checkout_create_requires_customer_when_fixed() {
        let result = validate_checkout_create(
            Some(false),
            &Some("Jose".to_string()),
            &Some("jose@test.com".to_string()),
            &None,
            &None,
            None,
            &None,
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("customer-tax-id"));
    }

    #[test]
    fn validate_checkout_create_validates_email() {
        let result = validate_checkout_create(
            None,
            &None,
            &Some("email-invalido".to_string()),
            &None,
            &None,
            None,
            &None,
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("e-mail"));
    }

    #[test]
    fn validate_checkout_create_fixed_shipping_requires_amount() {
        let result = validate_checkout_create(
            None,
            &None,
            &None,
            &None,
            &Some("FIXED".to_string()),
            None,
            &None,
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("shipping-amount"));
    }

    #[test]
    fn validate_checkout_create_rejects_invalid_payment_method() {
        let result = validate_checkout_create(
            None,
            &None,
            &None,
            &None,
            &None,
            None,
            &Some("CREDIT_CARD,PIX,TED".to_string()),
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("TED"));
    }

    #[test]
    fn validate_checkout_create_accepts_valid_payment_methods() {
        let result = validate_checkout_create(
            None,
            &None,
            &None,
            &None,
            &None,
            None,
            &Some("CREDIT_CARD,DEBIT_CARD,BOLETO,PIX".to_string()),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn normalize_key_type_accepts_card_and_webhook() {
        assert_eq!(normalize_key_type("card").unwrap(), "card");
        assert_eq!(normalize_key_type("WEBHOOK").unwrap(), "webhook");
    }

    #[test]
    fn normalize_key_type_rejects_legacy_types() {
        assert!(normalize_key_type("CARD_ANDROID").is_err());
        assert!(normalize_key_type("IOS").is_err());
        assert!(normalize_key_type("").is_err());
    }
}
