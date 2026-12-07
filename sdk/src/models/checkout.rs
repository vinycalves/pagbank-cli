use serde::{Deserialize, Serialize};

use super::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkout {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<CheckoutCustomer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_modifiable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<CheckoutItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<CheckoutPaymentMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_methods_configs: Option<Vec<CheckoutPaymentMethodConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_waiting_time: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_urls: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_notification_urls: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_plan: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Link>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutCustomer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<CheckoutPhone>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutPhone {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub quantity: i32,
    pub unit_amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutPaymentMethod {
    #[serde(rename = "type")]
    pub payment_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brands: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutPaymentMethodConfig {
    #[serde(rename = "type")]
    pub payment_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_options: Option<Vec<CheckoutConfigOption>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutConfigOption {
    pub option: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCheckoutRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<CheckoutCustomer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_modifiable: Option<bool>,
    pub items: Vec<CheckoutItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<CheckoutPaymentMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_methods_configs: Option<Vec<CheckoutPaymentMethodConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_waiting_time: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_urls: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_notification_urls: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_plan: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_deserialization() {
        let json = r#"{
            "id": "CHEC_XXXX",
            "reference_id": "ped-001",
            "expiration_date": "2023-08-14T19:09:10-03:00",
            "created_at": "2023-06-14T16:34:30-03:00",
            "status": "ACTIVE",
            "customer_modifiable": true,
            "items": [{
                "reference_id": "ITEM01",
                "name": "Nome do Produto",
                "quantity": 1,
                "unit_amount": 500
            }],
            "payment_methods": [
                {"type": "CREDIT_CARD", "brands": ["MASTERCARD", "VISA"]},
                {"type": "PIX"}
            ],
            "links": [
                {"rel": "PAY", "href": "https://pagamento.pagseguro.uol.com.br/pagamento?code=XXXX", "method": "GET"},
                {"rel": "SELF", "href": "https://api.pagseguro.com/checkouts/CHEC_XXXX", "method": "GET"}
            ]
        }"#;
        let checkout: Checkout = serde_json::from_str(json).unwrap();
        assert_eq!(checkout.id.as_deref(), Some("CHEC_XXXX"));
        assert_eq!(checkout.status.as_deref(), Some("ACTIVE"));
        let items = checkout.items.unwrap();
        assert_eq!(items[0].unit_amount, 500);
        let methods = checkout.payment_methods.unwrap();
        assert_eq!(methods[0].payment_type, "CREDIT_CARD");
        assert_eq!(methods[1].payment_type, "PIX");
        let links = checkout.links.unwrap();
        assert_eq!(links[0].rel, "PAY");
        assert_eq!(links[0].link_type, "GET");
    }

    #[test]
    fn create_checkout_request_serialization() {
        let request = CreateCheckoutRequest {
            reference_id: Some("ped-001".to_string()),
            expiration_date: None,
            customer: None,
            customer_modifiable: Some(true),
            items: vec![CheckoutItem {
                reference_id: Some("ITEM01".to_string()),
                name: "Produto".to_string(),
                description: None,
                quantity: 1,
                unit_amount: 500,
                image_url: None,
            }],
            additional_amount: None,
            discount_amount: None,
            shipping: None,
            payment_methods: Some(vec![CheckoutPaymentMethod {
                payment_type: "PIX".to_string(),
                brands: None,
            }]),
            payment_methods_configs: None,
            soft_descriptor: None,
            redirect_url: Some("https://meusite.com".to_string()),
            redirect_waiting_time: None,
            return_url: None,
            notification_urls: None,
            payment_notification_urls: None,
            recurrence_plan: None,
        };
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["items"][0]["name"], "Produto");
        assert_eq!(json["items"][0]["unit_amount"], 500);
        assert_eq!(json["payment_methods"][0]["type"], "PIX");
        assert_eq!(json["redirect_url"], "https://meusite.com");
        assert!(json.get("shipping").is_none());
    }
}
