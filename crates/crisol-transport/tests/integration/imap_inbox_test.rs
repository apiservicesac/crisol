use crisol_transport::{EgressPolicy, ImapInbox, ImapSettings};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

const MESSAGE: &str = "From: lucia@andina.example\r\nSubject: Hola\r\n\r\nPrimer correo\r\n";

async fn fake_server(listener: TcpListener) -> Vec<String> {
    let (socket, _) = listener.accept().await.unwrap();
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);
    writer.write_all(b"* OK fake IMAP ready\r\n").await.unwrap();
    let mut commands = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).await.unwrap() == 0 {
            break;
        }
        let line = line.trim_end().to_owned();
        let (tag, command) = line.split_once(' ').unwrap();
        commands.push(command.to_owned());
        let reply = match command {
            "UID SEARCH UNSEEN" => "* SEARCH 7\r\n".to_owned(),
            fetch if fetch.starts_with("UID FETCH 7") => {
                format!(
                    "* 1 FETCH (UID 7 BODY[] {{{}}}\r\n{MESSAGE})\r\n",
                    MESSAGE.len()
                )
            }
            "LOGOUT" => "* BYE\r\n".to_owned(),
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
    commands
}

#[tokio::test]
async fn the_inbox_gives_the_unseen_messages_and_marks_them_seen() {
    EgressPolicy::allow_private_networks();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(fake_server(listener));
    let settings = ImapSettings {
        host: "127.0.0.1".to_owned(),
        port,
        user: "ventas@crisol.example".to_owned(),
        password: "clave \"segura\"".to_owned(),
        ssl: false,
    };
    let messages = ImapInbox::unseen(&settings, 10).await.unwrap();
    assert_eq!(messages, vec![MESSAGE.as_bytes().to_vec()]);
    let commands = server.await.unwrap();
    assert_eq!(
        commands[0],
        "LOGIN \"ventas@crisol.example\" \"clave \\\"segura\\\"\""
    );
    assert!(commands.contains(&"UID STORE 7 +FLAGS.SILENT (\\Seen)".to_owned()));
    assert_eq!(commands.last().map(String::as_str), Some("LOGOUT"));
}
