use crisol_transport::IncomingEmail;

const RAW: &str = "From: \"Lucía Quispe\" <Lucia@Andina.example>\r\n\
To: ventas@crisol.example, otro@crisol.example\r\n\
Cc: contabilidad@andina.example\r\n\
Subject: =?UTF-8?Q?Cotizaci=C3=B3n?=\r\n\
Message-ID: <reply-1@andina.example>\r\n\
In-Reply-To: <original-7@crisol>\r\n\
References: <thread-1@crisol> <original-7@crisol>\r\n\
Date: Mon, 14 Dec 2026 10:00:00 -0500\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b1\"\r\n\
\r\n\
--b1\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Hola,\r\nadjunto el pedido.\r\n\
--b1\r\n\
Content-Type: text/csv; name=\"pedido.csv\"\r\n\
Content-Disposition: attachment; filename=\"pedido.csv\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
cHJvZHVjdG8sY2FudGlkYWQK\r\n\
--b1--\r\n";

#[test]
fn incoming_emails_give_their_sender_recipients_thread_body_and_files() {
    let email = IncomingEmail::parse(RAW.as_bytes()).expect("a valid email");
    assert_eq!(
        email.message_id.as_deref(),
        Some("<reply-1@andina.example>")
    );
    assert_eq!(email.from_address.as_deref(), Some("Lucia@Andina.example"));
    assert_eq!(
        email.email_from.as_deref(),
        Some("\"Lucía Quispe\" <Lucia@Andina.example>")
    );
    assert_eq!(
        email.to,
        vec!["ventas@crisol.example", "otro@crisol.example"]
    );
    assert_eq!(email.cc, vec!["contabilidad@andina.example"]);
    assert_eq!(email.subject.as_deref(), Some("Cotización"));
    assert!(email.references.contains(&"<original-7@crisol>".to_owned()));
    assert!(email.references.contains(&"<thread-1@crisol>".to_owned()));
    assert!(
        email.body_html.contains("adjunto el pedido."),
        "{}",
        email.body_html
    );
    assert_eq!(email.attachments.len(), 1);
    assert_eq!(email.attachments[0].name, "pedido.csv");
    assert_eq!(email.attachments[0].mimetype, "text/csv");
    assert_eq!(email.attachments[0].content, b"producto,cantidad\n");
    assert!(email.date.is_some());
}
