use anyhow::Result;

use crate::cli::CheckoutsAction;
use crate::output;

fn payment_methods_json(methods: &str) -> Vec<serde_json::Value> {
    methods
        .split(',')
        .map(str::trim)
        .filter(|method| !method.is_empty())
        .map(|method| serde_json::json!({ "type": method.to_uppercase() }))
        .collect()
}

pub async fn run(
    action: CheckoutsAction,
    env_override: Option<&str>,
    output_fmt: &crate::cli::OutputFormat,
) -> Result<()> {
    let client = crate::client::load_client(env_override)?;

    match action {
        CheckoutsAction::Create {
            reference_id,
            item,
            item_qty,
            item_amount,
            item_description,
            item_image_url,
            customer_name,
            customer_email,
            customer_tax_id,
            customer_phone_country,
            customer_phone_area,
            customer_phone_number,
            customer_modifiable,
            additional_amount,
            discount_amount,
            soft_descriptor,
            redirect_url,
            redirect_waiting_time,
            return_url,
            notification_url,
            payment_notification_url,
            expiration_date,
            payment_methods,
            shipping_type,
            shipping_amount,
        } => {
            if let Err(msg) = crate::validators::validate_amount(item_amount, "item_amount") {
                anyhow::bail!(msg);
            }
            if item_qty <= 0 {
                anyhow::bail!("quantidade do item deve ser maior que zero");
            }
            if let Err(msg) = crate::errors::validate_checkout_create(
                customer_modifiable,
                &customer_name,
                &customer_email,
                &customer_tax_id,
                &shipping_type,
                shipping_amount,
                &payment_methods,
            ) {
                anyhow::bail!(msg);
            }

            let mut item_body = serde_json::json!({
                "name": item,
                "quantity": item_qty,
                "unit_amount": item_amount,
            });
            if let Some(description) = item_description {
                item_body["description"] = serde_json::json!(description);
            }
            if let Some(image_url) = item_image_url {
                item_body["image_url"] = serde_json::json!(image_url);
            }

            let mut body = serde_json::json!({ "items": [item_body] });

            if let Some(reference_id) = reference_id {
                body["reference_id"] = serde_json::json!(reference_id);
            }
            if let Some(expiration_date) = expiration_date {
                body["expiration_date"] = serde_json::json!(expiration_date);
            }
            if let Some(additional_amount) = additional_amount {
                body["additional_amount"] = serde_json::json!(additional_amount);
            }
            if let Some(discount_amount) = discount_amount {
                body["discount_amount"] = serde_json::json!(discount_amount);
            }
            if let Some(soft_descriptor) = soft_descriptor {
                body["soft_descriptor"] = serde_json::json!(soft_descriptor);
            }
            if let Some(redirect_url) = redirect_url {
                body["redirect_url"] = serde_json::json!(redirect_url);
            }
            if let Some(redirect_waiting_time) = redirect_waiting_time {
                body["redirect_waiting_time"] = serde_json::json!(redirect_waiting_time);
            }
            if let Some(return_url) = return_url {
                body["return_url"] = serde_json::json!(return_url);
            }
            if let Some(url) = notification_url {
                body["notification_urls"] = serde_json::json!([url]);
            }
            if let Some(url) = payment_notification_url {
                body["payment_notification_urls"] = serde_json::json!([url]);
            }
            if let Some(methods) = payment_methods {
                body["payment_methods"] = serde_json::json!(payment_methods_json(&methods));
            }
            if let Some(shipping_type) = shipping_type {
                let mut shipping = serde_json::json!({ "type": shipping_type });
                if let Some(amount) = shipping_amount {
                    shipping["amount"] = serde_json::json!(amount);
                }
                body["shipping"] = shipping;
            }

            let has_phone = customer_phone_country.is_some()
                || customer_phone_area.is_some()
                || customer_phone_number.is_some();
            let has_customer = customer_name.is_some()
                || customer_email.is_some()
                || customer_tax_id.is_some()
                || has_phone;
            if has_customer {
                let mut customer = serde_json::json!({});
                if let Some(name) = customer_name {
                    customer["name"] = serde_json::json!(name);
                }
                if let Some(email) = customer_email {
                    customer["email"] = serde_json::json!(email);
                }
                if let Some(tax_id) = customer_tax_id {
                    customer["tax_id"] = serde_json::json!(tax_id);
                }
                if has_phone {
                    let mut phone = serde_json::json!({});
                    if let Some(country) = customer_phone_country {
                        phone["country"] = serde_json::json!(country);
                    }
                    if let Some(area) = customer_phone_area {
                        phone["area"] = serde_json::json!(area);
                    }
                    if let Some(number) = customer_phone_number {
                        phone["number"] = serde_json::json!(number);
                    }
                    customer["phone"] = phone;
                }
                body["customer"] = customer;
            }
            if let Some(modifiable) = customer_modifiable {
                body["customer_modifiable"] = serde_json::json!(modifiable);
            }

            let result = pagbank_sdk::endpoints::checkouts::create(&client, &body).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => {
                    output::print_object_table("Checkout Criado", &val)
                }
            }
            Ok(())
        }
        CheckoutsAction::Get { id } => {
            let result = pagbank_sdk::endpoints::checkouts::get(&client, &id).await?;
            let val = serde_json::to_value(result)?;
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => output::print_object_table("Checkout", &val),
            }
            Ok(())
        }
        CheckoutsAction::Activate { id } => {
            let result = pagbank_sdk::endpoints::checkouts::activate(&client, &id).await?;
            let val = serde_json::to_value(result)?;
            output::print_success("Checkout ativado");
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => output::print_object_table("Checkout", &val),
            }
            Ok(())
        }
        CheckoutsAction::Deactivate { id } => {
            let result = pagbank_sdk::endpoints::checkouts::deactivate(&client, &id).await?;
            let val = serde_json::to_value(result)?;
            output::print_success("Checkout inativado");
            match output_fmt {
                crate::cli::OutputFormat::Json => output::print_json(&val),
                crate::cli::OutputFormat::Table => output::print_object_table("Checkout", &val),
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payment_methods_json_uppercases_and_trims() {
        let methods = payment_methods_json(" credit_card, pix ,BOLETO,");
        assert_eq!(methods.len(), 3);
        assert_eq!(methods[0]["type"], "CREDIT_CARD");
        assert_eq!(methods[1]["type"], "PIX");
        assert_eq!(methods[2]["type"], "BOLETO");
    }
}
