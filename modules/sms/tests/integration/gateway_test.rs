use crisol_module_sms::services::HttpSmsGateway;

fn gateway(method: &str, url: &str) -> HttpSmsGateway {
    HttpSmsGateway {
        url: url.to_owned(),
        method: method.to_owned(),
        auth_header: HttpSmsGateway::parse_header("X-Api-Key:  secret "),
        body_template: r#"{"to": "{{to}}", "text": "{{text}}", "reference": "{{id}}"}"#.to_owned(),
    }
}

#[test]
fn a_post_sends_the_json_body_with_the_number_and_the_text_escaped() {
    let request = gateway("POST", "https://sms.example.com/v1/send").request(
        "+51987654321",
        "Hola \"Ana\"\nTu pedido & más",
        "c0ffee",
    );
    assert_eq!(request.method, "POST");
    assert_eq!(request.url, "https://sms.example.com/v1/send");
    assert!(
        request
            .headers
            .contains(&("X-Api-Key".to_owned(), "secret".to_owned()))
    );
    let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(body["to"], "+51987654321");
    assert_eq!(body["text"], "Hola \"Ana\"\nTu pedido & más");
    assert_eq!(body["reference"], "c0ffee");
}

#[test]
fn a_get_puts_the_number_and_the_text_url_encoded_in_the_url() {
    let request = gateway(
        "GET",
        "https://sms.example.com/send?to={{to}}&msg={{text}}&ref={{id}}",
    )
    .request("+51987654321", "Hola & adiós", "c0ffee");
    assert_eq!(
        request.url,
        "https://sms.example.com/send?to=%2B51987654321&msg=Hola+%26+adi%C3%B3s&ref=c0ffee"
    );
    assert!(request.body.is_empty());
}

#[test]
fn header_lines_need_a_name() {
    assert_eq!(
        HttpSmsGateway::parse_header("Authorization: Bearer abc"),
        Some(("Authorization".to_owned(), "Bearer abc".to_owned()))
    );
    assert_eq!(HttpSmsGateway::parse_header(": value"), None);
    assert_eq!(HttpSmsGateway::parse_header("no colon"), None);
}
