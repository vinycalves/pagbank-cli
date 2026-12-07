use anyhow::Result;
use pagbank_sdk::models::charge::{Card, CardHolder};

use crate::cli::OrdersAction;
use crate::output;

fn make_pix(
    holder: Option<(&str, &str)>,
    expiration_date: Option<String>,
    enrollment_id: Option<String>,
    user_tax_id: Option<String>,
) -> serde_json::Value {
    let mut pix = serde_json::json!({});
    if let Some((name, tax_id)) = holder {
        pix["holder"] = serde_json::json!({ "name": name, "tax_id": tax_id });
    }
    if let Some(expiration) = expiration_date {
        pix["expiration_date"] = serde_json::json!(expiration);
    }
    if let (Some(enrollment_id), Some(user_tax_id)) = (enrollment_id, user_tax_id) {
        pix["jsr"] = serde_json::json!({
            "enrollment_id": enrollment_id,
            "user_tax_id": user_tax_id,
        });
    }
    pix
}

fn ensure_pix_only_flags(
    method: &str,
    pix_expiration: &Option<String>,
    enrollment_id: &Option<String>,
    user_tax_id: &Option<String>,
) -> Result<()> {
    if !method.eq_ignore_ascii_case("pix")
        && (pix_expiration.is_some() || enrollment_id.is_some() || user_tax_id.is_some())
    {
        anyhow::bail!(
            "--pix-expiration, --pix-enrollment-id e --pix-user-tax-id só se aplicam ao método pix"
        );
    }
    Ok(())
}

pub async fn run(
    action: OrdersAction,
    env_override: Option<&str>,
    output_fmt: &crate::cli::OutputFormat,
) -> Result<()> {
    let client = crate::client::load_client(env_override)?;

    match action {
        OrdersAction::Create {
            reference_id,
            customer_name,
            customer_email,
            customer_tax_id,
            item,
            item_qty,
            item_amount,
            method,
            card_number,
            card_exp_month,
            card_exp_year,
            card_cvv,
            card_holder_name,
            card_holder_tax_id,
            installments,
            soft_descriptor,
            notification_url,
            qr_amount,
            qr_expiration,
            pix_expiration,
            pix_enrollment_id,
            pix_user_tax_id,
            card_encrypted,
            pix,
            pix_save,
        } => {
            if let Err(msg) = crate::validators::validate_email(&customer_email) {
                anyhow::bail!(msg);
            }
            if let Err(msg) = crate::validators::validate_tax_id(&customer_tax_id) {
                anyhow::bail!(msg);
            }
            let card_opt = card_number.as_deref().map(|n| crate::validators::CardInfo {
                number: n,
                exp_month: card_exp_month,
                exp_year: card_exp_year,
                cvv: card_cvv.as_deref(),
            });
            if let Err(msg) = crate::errors::validate_order_create(
                &method,
                qr_amount,
                card_opt.as_ref(),
                card_encrypted.as_deref(),
            ) {
                anyhow::bail!(msg);
            }
            if let Err(msg) =
                crate::errors::validate_pix_jsr_pair(&pix_enrollment_id, &pix_user_tax_id)
            {
                anyhow::bail!(msg);
            }
            ensure_pix_only_flags(
                &method,
                &pix_expiration,
                &pix_enrollment_id,
                &pix_user_tax_id,
            )?;

            let total = item_amount
                .checked_mul(i64::from(item_qty))
                .ok_or_else(|| {
                    anyhow::anyhow!("valor total do pedido excede o limite suportado")
                })?;
            if let Err(msg) = crate::validators::validate_amount(total, "item_amount") {
                anyhow::bail!(msg);
            }

            let mut body = serde_json::json!({
                "reference_id": reference_id,
                "customer": {
                    "name": customer_name,
                    "email": customer_email,
                    "tax_id": customer_tax_id,
                },
                "items": [{
                    "name": item,
                    "quantity": item_qty,
                    "unit_amount": item_amount,
                }],
                "notification_urls": if let Some(url) = notification_url {
                    serde_json::json!([url])
                } else {
                    serde_json::json!([])
                },
            });

            match method.to_lowercase().as_str() {
                "pagbank" => {
                    let mut qr_code = serde_json::json!({
                        "amount": { "value": qr_amount.unwrap_or(total), "currency": "BRL" },
                        "arrangements": ["PAGBANK"],
                    });
                    if let Some(expiration) = qr_expiration {
                        qr_code["expiration_date"] = serde_json::json!(expiration);
                    }
                    body["qr_codes"] = serde_json::json!([qr_code]);
                }
                "pix" => {
                    let pix_data = make_pix(
                        Some((&customer_name, &customer_tax_id)),
                        pix_expiration,
                        pix_enrollment_id,
                        pix_user_tax_id,
                    );
                    body["charges"] = serde_json::json!([{
                        "amount": { "value": total, "currency": "BRL" },
                        "payment_method": {
                            "type": "PIX",
                            "pix": pix_data,
                        },
                    }]);
                }
                "credit_card" | "debit_card" => {
                    let card = if let Some(encrypted) = card_encrypted {
                        serde_json::json!({
                            "encrypted": encrypted,
                            "holder": {
                                "name": card_holder_name.unwrap_or_default(),
                                "tax_id": card_holder_tax_id.unwrap_or_default(),
                            },
                        })
                    } else {
                        serde_json::json!({
                            "number": card_number.unwrap_or_default(),
                            "exp_month": card_exp_month.unwrap_or(0),
                            "exp_year": card_exp_year.unwrap_or(0),
                            "security_code": card_cvv.unwrap_or_default(),
                            "holder": {
                                "name": card_holder_name.unwrap_or_default(),
                                "tax_id": card_holder_tax_id.unwrap_or_default(),
                            },
                        })
                    };
                    let mut payment_method = serde_json::json!({ "type": method.to_uppercase() });
                    payment_method["card"] = card;
                    if method.to_lowercase() == "credit_card" {
                        payment_method["capture"] = serde_json::json!(true);
                        if let Some(inst) = installments {
                            payment_method["installments"] = serde_json::json!(inst);
                        }
                        if let Some(desc) = soft_descriptor {
                            payment_method["soft_descriptor"] = serde_json::json!(desc);
                        }
                    }
                    body["charges"] = serde_json::json!([{
                        "amount": { "value": total, "currency": "BRL" },
                        "payment_method": payment_method,
                    }]);
                }
                _ => anyhow::bail!("método de pagamento inválido: {method}"),
            }

            let result =
                pagbank_sdk::endpoints::orders::create(&client, &body, &Default::default()).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Pedido Criado", &val)
                }
            }
            crate::pix::handle_pix_order(&client, &val, pix, pix_save.as_deref(), output_fmt).await;
            Ok(())
        }
        OrdersAction::Get { id } => {
            let result = pagbank_sdk::endpoints::orders::get(&client, &id).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => output::print_object_table("Pedido", &val),
            }
            Ok(())
        }
        OrdersAction::Charge { charge_id } => {
            let result = pagbank_sdk::endpoints::charges::get(&client, &charge_id).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Pagamento (Cobrança)", &val)
                }
            }
            Ok(())
        }
        OrdersAction::List { charge_id } => {
            let params = vec![("charge_id".to_string(), charge_id)];
            let result = pagbank_sdk::endpoints::orders::list(&client, &params).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    if let Some(arr) = val.as_array() {
                        let rows: Vec<Vec<String>> = arr
                            .iter()
                            .map(|o| {
                                vec![
                                    o["id"].as_str().unwrap_or("").to_string(),
                                    o["reference_id"].as_str().unwrap_or("").to_string(),
                                    o["charges"][0]["status"].as_str().unwrap_or("").to_string(),
                                    o["charges"][0]["amount"]["value"].to_string(),
                                ]
                            })
                            .collect();
                        output::print_table(&["ID", "Referência", "Status", "Valor"], rows);
                    }
                }
            }
            Ok(())
        }
        OrdersAction::Pay {
            order_id,
            method,
            card_number,
            card_exp_month,
            card_exp_year,
            card_cvv,
            card_holder_name,
            card_holder_tax_id,
            installments,
            soft_descriptor,
            card_id,
            card_encrypted,
            pix_expiration,
            pix_enrollment_id,
            pix_user_tax_id,
        } => {
            if let Err(msg) =
                crate::errors::validate_pix_jsr_pair(&pix_enrollment_id, &pix_user_tax_id)
            {
                anyhow::bail!(msg);
            }
            ensure_pix_only_flags(
                &method,
                &pix_expiration,
                &pix_enrollment_id,
                &pix_user_tax_id,
            )?;

            let mut payment_method = serde_json::json!({ "type": method.to_uppercase() });

            match method.to_lowercase().as_str() {
                "credit_card" | "debit_card" => {
                    let card = if let Some(encrypted) = card_encrypted {
                        if card_number.is_some() {
                            anyhow::bail!(
                                "informe apenas um: dados abertos do cartão (--card-number) ou --card-encrypted"
                            );
                        }
                        serde_json::json!({
                            "encrypted": encrypted,
                            "holder": {
                                "name": card_holder_name.unwrap_or_default(),
                                "tax_id": card_holder_tax_id.unwrap_or_default(),
                            },
                        })
                    } else if let Some(id) = card_id {
                        serde_json::json!({ "id": id })
                    } else {
                        if let Err(msg) =
                            crate::validators::validate_card(&crate::validators::CardInfo {
                                number: card_number.as_deref().unwrap_or_default(),
                                exp_month: card_exp_month,
                                exp_year: card_exp_year,
                                cvv: card_cvv.as_deref(),
                            })
                        {
                            anyhow::bail!(msg);
                        }
                        serde_json::json!({
                            "number": card_number.unwrap_or_default(),
                            "exp_month": card_exp_month.unwrap_or(0),
                            "exp_year": card_exp_year.unwrap_or(0),
                            "security_code": card_cvv.unwrap_or_default(),
                            "holder": {
                                "name": card_holder_name.unwrap_or_default(),
                                "tax_id": card_holder_tax_id.unwrap_or_default(),
                            },
                        })
                    };
                    payment_method["card"] = card;
                    if method.to_lowercase() == "credit_card" {
                        payment_method["capture"] = serde_json::json!(true);
                        if let Some(inst) = installments {
                            payment_method["installments"] = serde_json::json!(inst);
                        }
                        if let Some(desc) = soft_descriptor {
                            payment_method["soft_descriptor"] = serde_json::json!(desc);
                        }
                    }
                }
                "pix"
                    if pix_expiration.is_some()
                        || pix_enrollment_id.is_some()
                        || pix_user_tax_id.is_some() =>
                {
                    payment_method["pix"] =
                        make_pix(None, pix_expiration, pix_enrollment_id, pix_user_tax_id);
                }
                "pix" => {}
                _ => anyhow::bail!(
                    "método de pagamento inválido: {method}. Use pix, credit_card ou debit_card"
                ),
            }

            let body = serde_json::json!({ "payment_method": payment_method });
            let result = pagbank_sdk::endpoints::orders::pay(&client, &order_id, &body).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => output::print_object_table("Pedido Pago", &val),
            }
            Ok(())
        }
        OrdersAction::Capture { charge_id, amount } => {
            let body = match amount {
                Some(value) => {
                    if let Err(msg) = crate::validators::validate_amount(value, "amount") {
                        anyhow::bail!(msg);
                    }
                    Some(serde_json::json!({ "amount": { "value": value } }))
                }
                None => None,
            };
            let result =
                pagbank_sdk::endpoints::charges::capture(&client, &charge_id, body.as_ref())
                    .await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Pagamento Capturado", &val)
                }
            }
            Ok(())
        }
        OrdersAction::Cancel { charge_id, amount } => {
            let body = match amount {
                Some(value) => {
                    if let Err(msg) = crate::validators::validate_amount(value, "amount") {
                        anyhow::bail!(msg);
                    }
                    Some(serde_json::json!({ "amount": { "value": value } }))
                }
                None => None,
            };
            let result =
                pagbank_sdk::endpoints::charges::cancel(&client, &charge_id, body.as_ref()).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Pagamento Cancelado", &val)
                }
            }
            Ok(())
        }
        OrdersAction::Split { order_id } => {
            let result = pagbank_sdk::endpoints::orders::get_split(&client, &order_id).await?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&result),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Divisão do Pagamento", &result)
                }
            }
            Ok(())
        }
        OrdersAction::SplitRelease { order_id } => {
            pagbank_sdk::endpoints::orders::release_split(&client, &order_id).await?;
            output::print_success("Divisão liberada com sucesso");
            Ok(())
        }
        OrdersAction::Fees { charge_id } => {
            let result = pagbank_sdk::endpoints::charges::get_costs(&client, &charge_id).await?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&result),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Taxas da Transação", &result)
                }
            }
            Ok(())
        }
        OrdersAction::ThreeDsSession => {
            let result = pagbank_sdk::endpoints::charges::create_3ds_session(&client).await?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&result),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Sessão 3DS", &result)
                }
            }
            Ok(())
        }
        OrdersAction::CardStore {
            number,
            encrypted,
            exp_month,
            exp_year,
            security_code,
            holder_name,
            holder_tax_id,
        } => {
            if let Err(msg) = crate::errors::validate_card_store(
                &encrypted,
                &number,
                exp_month,
                exp_year,
                &security_code,
            ) {
                anyhow::bail!(msg);
            }
            let holder = if holder_name.is_some() || holder_tax_id.is_some() {
                Some(CardHolder {
                    name: holder_name,
                    tax_id: holder_tax_id,
                })
            } else {
                None
            };
            let card = Card {
                id: None,
                encrypted,
                number,
                network_token: None,
                exp_month,
                exp_year,
                security_code,
                store: None,
                brand: None,
                product: None,
                first_digits: None,
                last_digits: None,
                holder,
                wallet: None,
            };
            let result = pagbank_sdk::endpoints::charges::store_card(&client, &card).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Cartão Armazenado", &val)
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_pix_with_biometria() {
        let pix = make_pix(
            Some(("Jose", "12345678909")),
            Some("2026-08-04T17:29:00.000-03:00".to_string()),
            Some("ENRO_xxx".to_string()),
            Some("76109277673".to_string()),
        );
        assert_eq!(pix["holder"]["name"], "Jose");
        assert_eq!(pix["expiration_date"], "2026-08-04T17:29:00.000-03:00");
        assert_eq!(pix["jsr"]["enrollment_id"], "ENRO_xxx");
        assert_eq!(pix["jsr"]["user_tax_id"], "76109277673");
    }

    #[test]
    fn make_pix_without_optional_fields() {
        let pix = make_pix(None, None, None, None);
        assert_eq!(pix, serde_json::json!({}));
    }

    #[test]
    fn ensure_pix_only_flags_rejects_non_pix() {
        let result =
            ensure_pix_only_flags("credit_card", &Some("2026-08-04".to_string()), &None, &None);
        assert!(result.is_err());
    }

    #[test]
    fn ensure_pix_only_flags_accepts_pix() {
        let result = ensure_pix_only_flags(
            "pix",
            &Some("2026-08-04".to_string()),
            &Some("ENRO_1".to_string()),
            &Some("12345678909".to_string()),
        );
        assert!(result.is_ok());
    }
}
