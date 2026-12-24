//! The contacts of an account, against a Radicale and a server for contacts alone.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

use bespex_dav::testing::{PASSWORD, USER, radicale};
use bespex_dav::{Account, Cards, Client, Error, Kind, Precondition, Url};

fn put(client: &Client, book: &Url, name: &str, lines: &str) {
    let url = client.entry_url(book, name).unwrap();
    let body = format!("BEGIN:VCARD\r\nVERSION:3.0\r\n{lines}END:VCARD\r\n");
    let before = client.get(&url).unwrap().and_then(|e| e.etag);
    let condition = before.map_or(Precondition::Create, Precondition::Unchanged);
    client
        .put(&url, Kind::AddressBook, &body, &condition)
        .unwrap();
}

fn names(cards: &Cards) -> Vec<String> {
    cards.contacts().into_iter().map(|c| c.name).collect()
}

fn account(address: &str, password: &str) -> Account {
    Account {
        address: address.into(),
        contacts: None,
        user: USER.into(),
        password: password.into(),
    }
}

#[test]
fn contacts_of_all_books_are_read_and_follow_what_changes() {
    let Some(server) = radicale() else { return };
    let account = account(&server.url, PASSWORD);
    let (client, home) = account.address_books().unwrap();
    let home = home.unwrap();
    let family = client.make_address_book(&home, "Familie").unwrap().url;
    let work = client.make_address_book(&home, "Arbeit").unwrap().url;
    client
        .make_calendar(&home, "Kalender", &["VEVENT"])
        .unwrap();
    put(
        &client,
        &family,
        "lea.vcf",
        "UID:lea\r\nFN:Lea\r\nN:;Lea;;;\r\nEMAIL:lea@example.org\r\n",
    );
    put(
        &client,
        &work,
        "berg.vcf",
        "UID:berg\r\nFN:Dr. Berg\r\nN:Berg;;;;\r\n",
    );

    let mut cards = Cards::default();
    assert!(!cards.read);
    assert!(cards.refresh(&account).unwrap().is_empty());
    assert_eq!(names(&cards), ["Dr. Berg", "Lea"]);
    assert_eq!(cards.contacts()[1].emails, ["lea@example.org"]);

    // kept on disk in between
    let mut cards: Cards = serde_json::from_str(&serde_json::to_string(&cards).unwrap()).unwrap();
    put(
        &client,
        &family,
        "lea.vcf",
        "UID:lea\r\nFN:Lea Meier\r\nN:Meier;Lea;;;\r\n",
    );
    put(
        &client,
        &family,
        "tom.vcf",
        "UID:tom\r\nFN:Tom\r\nN:;Tom;;;\r\n",
    );
    let berg = client.entry_url(&work, "berg.vcf").unwrap();
    client.delete(&berg, None).unwrap();
    cards.refresh(&account).unwrap();
    assert_eq!(names(&cards), ["Lea Meier", "Tom"]);
}

#[test]
fn a_refused_sign_in_leaves_what_was_read() {
    let Some(server) = radicale() else { return };
    let right = account(&server.url, PASSWORD);
    let (client, home) = right.address_books().unwrap();
    let book = client.make_address_book(&home.unwrap(), "Familie").unwrap();
    put(
        &client,
        &book.url,
        "lea.vcf",
        "UID:lea\r\nFN:Lea\r\nN:;Lea;;;\r\n",
    );
    let mut cards = Cards::default();
    cards.refresh(&right).unwrap();
    let refused = cards.refresh(&account(&server.url, "falsch"));
    assert!(matches!(refused, Err(Error::Unauthorized)));
    assert_eq!(names(&cards), ["Lea"]);
}

/// It knows no calendars, and says so only at `/.well-known/carddav`.
#[test]
fn a_server_for_contacts_alone_is_found() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut reader = BufReader::new(stream.unwrap());
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                    length = n.trim().parse().unwrap();
                }
                head += &line;
            }
            reader.read_exact(&mut vec![0; length]).unwrap();
            let prop = if head.contains(" /.well-known/carddav ") {
                "<d:current-user-principal><d:href>/me/</d:href></d:current-user-principal>"
            } else if head.contains(" /me/ ") {
                "<a:addressbook-home-set><d:href>/books/</d:href></a:addressbook-home-set>"
            } else {
                ""
            };
            let (status, body) = match prop {
                "" => ("404 Not Found", String::new()),
                prop => (
                    "207 Multi-Status",
                    format!(
                        r#"<d:multistatus xmlns:d="DAV:" xmlns:a="urn:ietf:params:xml:ns:carddav"><d:response><d:href>/</d:href><d:propstat><d:prop>{prop}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
                    ),
                ),
            };
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            reader.get_mut().write_all(answer.as_bytes()).unwrap();
        }
    });
    let (_, home) = account(&address, "x").address_books().unwrap();
    assert_eq!(home.unwrap().path(), "/books/");
}
