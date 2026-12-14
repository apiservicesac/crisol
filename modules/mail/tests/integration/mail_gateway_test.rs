use crisol_core::{FieldValues, Value};
use crisol_module_mail::services::{FetchmailServers, MailGateway};
use crisol_transport::EgressPolicy;
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

use crate::support::MailFixture;

fn email(message_id: &str, to: &str, subject: &str, extra: &str) -> String {
    format!(
        "From: \"Lucía Quispe\" <lucia@andina.example>\r\nTo: {to}\r\nSubject: {subject}\r\nMessage-ID: <{message_id}>\r\n{extra}MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nHola, quisiera una cotización.\r\n"
    )
}

#[tokio::test]
async fn incoming_emails_open_records_through_aliases_and_follow_their_threads() {
    let fixture = MailFixture::create("mail_gateway_routes").await;
    let mut environment = fixture.superuser().await;
    let partner_model = fixture
        .search(
            &mut environment,
            "ir.model",
            json!([["model", "=", "res.partner"]]),
            &["id"],
        )
        .await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    let domain = environment
        .create(
            "mail.alias.domain",
            vec![FieldValues::new().with("name", "crisol.example")],
        )
        .await
        .unwrap()
        .ids()[0];
    let alias = environment
        .create(
            "mail.alias",
            vec![
                FieldValues::new()
                    .with("alias_name", "ventas")
                    .with("alias_domain_id", domain)
                    .with("alias_model_id", partner_model)
                    .with("alias_defaults", r#"{"city": "Arequipa"}"#),
            ],
        )
        .await
        .unwrap();
    let full = alias
        .read(&mut environment, &["alias_full_name"])
        .await
        .unwrap();
    assert_eq!(
        full[0].get("alias_full_name"),
        Some(&Value::from("ventas@crisol.example"))
    );

    let first = email(
        "first@andina.example",
        "ventas@crisol.example",
        "Pedido de telas",
        "",
    );
    let (model, created) = MailGateway::process(&mut environment, first.as_bytes(), None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(model, "res.partner");
    let partner = environment
        .browse("res.partner", vec![created])
        .read(&mut environment, &["name", "city", "email"])
        .await
        .unwrap();
    assert_eq!(
        partner[0].get("name"),
        Some(&Value::from("Pedido de telas"))
    );
    assert_eq!(partner[0].get("city"), Some(&Value::from("Arequipa")));
    assert_eq!(
        partner[0].get("email"),
        Some(&Value::from("lucia@andina.example"))
    );
    let messages = fixture
        .messages(&mut environment, "res.partner", created)
        .await;
    let incoming = messages
        .iter()
        .find(|message| message.get("message_type") == Some(&Value::from("email")))
        .expect("the email is on the new record");
    assert!(
        incoming
            .get("body")
            .and_then(Value::as_text)
            .is_some_and(|body| body.contains("cotización"))
    );

    assert_eq!(
        MailGateway::process(&mut environment, first.as_bytes(), None)
            .await
            .unwrap(),
        None,
        "a duplicate is ignored"
    );

    let reply = email(
        "second@andina.example",
        "otra@crisol.example",
        "Re: Pedido de telas",
        "In-Reply-To: <first@andina.example>\r\n",
    );
    let (_, replied_on) = MailGateway::process(&mut environment, reply.as_bytes(), None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(replied_on, created, "a reply goes to its thread");
    let authored = fixture
        .search(
            &mut environment,
            "mail.message",
            json!([["message_id", "=", "<second@andina.example>"]]),
            &["author_id", "email_from"],
        )
        .await;
    assert_eq!(
        authored[0].get("author_id").and_then(Value::as_integer),
        Some(created),
        "the sender is now a known contact"
    );

    alias
        .write(
            &mut environment,
            FieldValues::new().with("alias_contact", "partners"),
        )
        .await
        .unwrap();
    let stranger = email("third@nadie.example", "ventas@crisol.example", "Hola", "")
        .replace("lucia@andina.example", "nadie@nadie.example");
    assert_eq!(
        MailGateway::process(&mut environment, stranger.as_bytes(), None)
            .await
            .unwrap(),
        None,
        "only known contacts may write to a partners alias"
    );
}

async fn fake_imap(listener: TcpListener, message: String) {
    let (socket, _) = listener.accept().await.unwrap();
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);
    writer.write_all(b"* OK ready\r\n").await.unwrap();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).await.unwrap() == 0 {
            break;
        }
        let (tag, command) = line.trim_end().split_once(' ').unwrap();
        let reply = match command {
            "UID SEARCH UNSEEN" => "* SEARCH 3\r\n".to_owned(),
            fetch if fetch.starts_with("UID FETCH 3") => format!(
                "* 1 FETCH (UID 3 BODY[] {{{}}}\r\n{message})\r\n",
                message.len()
            ),
            _ => String::new(),
        };
        writer
            .write_all(format!("{reply}{tag} OK done\r\n").as_bytes())
            .await
            .unwrap();
        if command == "LOGOUT" {
            break;
        }
    }
}

#[tokio::test]
async fn confirmed_servers_bring_their_unseen_emails_into_documents() {
    EgressPolicy::allow_private_networks();
    let fixture = MailFixture::create("mail_gateway_fetch").await;
    let mut environment = fixture.superuser().await;
    let partner_model = fixture
        .search(
            &mut environment,
            "ir.model",
            json!([["model", "=", "res.partner"]]),
            &["id"],
        )
        .await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = environment
        .create(
            "fetchmail.server",
            vec![
                FieldValues::new()
                    .with("name", "Ventas")
                    .with("server", "127.0.0.1")
                    .with("port", i64::from(port))
                    .with("is_ssl", false)
                    .with("user", "ventas@crisol.example")
                    .with("password", "secreta")
                    .with("object_id", partner_model)
                    .with("state", "done"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let imap = tokio::spawn(fake_imap(
        listener,
        email(
            "fetched@andina.example",
            "buzon@crisol.example",
            "Desde el buzón",
            "",
        ),
    ));
    let fetched = FetchmailServers::fetch_confirmed(&mut environment)
        .await
        .unwrap();
    imap.await.unwrap();
    assert_eq!(fetched, 1);
    let created = fixture
        .search(
            &mut environment,
            "res.partner",
            json!([["name", "=", "Desde el buzón"]]),
            &["id"],
        )
        .await;
    assert_eq!(created.len(), 1);
    let date = environment
        .browse("fetchmail.server", vec![server])
        .read(&mut environment, &["date"])
        .await
        .unwrap();
    assert!(matches!(date[0].get("date"), Some(Value::DateTime(_))));
}
