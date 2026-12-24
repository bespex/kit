//! The contacts of an account: read from all its address books, kept between reads, and seen as
//! [`Contact`]s. Only read; nothing here changes an address book.

use std::collections::HashMap;

use calcard::common::PartialDateTime;
use calcard::vcard::{VCard, VCardKind, VCardProperty, VCardValue};
use serde::{Deserialize, Serialize};

use crate::{Account, Client, Error, Kind, Missed, Result, Url};

/// One card. What it does not say is empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    /// The same in every app that reads this account.
    pub uid: Option<String>,
    /// The name as written, else the organization, else the first e-mail address.
    pub name: String,
    pub organization: String,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
    /// Postal addresses, each on one line: "Marktplatz 1, 28195 Bremen".
    pub addresses: Vec<String>,
    /// `yyyy-MM-dd`, or `--MM-dd` without a year.
    pub birthday: Option<String>,
}

impl Contact {
    /// `None` for what is no card, a group, or a card without anything to call it by.
    pub fn from_vcard(vcf: &str) -> Option<Self> {
        let card = VCard::parse(vcf).ok()?;
        if is_group(&card) {
            return None;
        }
        let first = |p: &VCardProperty| {
            card.property(p)
                .and_then(|e| e.values.first())
                .map(text)
                .unwrap_or_default()
        };
        let all = |p: &VCardProperty, scheme: &str| {
            let mut found: Vec<String> = Vec::new();
            for value in card.properties(p).filter_map(|e| e.values.first()) {
                let value = without(scheme, &text(value));
                if !value.is_empty() && !found.contains(&value) {
                    found.push(value);
                }
            }
            found
        };
        let emails = all(&VCardProperty::Email, "mailto:");
        let organization = first(&VCardProperty::Org);
        let name = [
            one_line(&first(&VCardProperty::Fn)),
            organization.clone(),
            emails.first().cloned().unwrap_or_default(),
        ]
        .into_iter()
        .find(|n| !n.is_empty())?;
        Some(Self {
            uid: card.uid().map(String::from),
            name,
            organization,
            emails,
            phones: all(&VCardProperty::Tel, "tel:"),
            addresses: card
                .properties(&VCardProperty::Adr)
                .map(|a| address(&a.values))
                .filter(|a| !a.is_empty())
                .collect(),
            birthday: card
                .property(&VCardProperty::Bday)
                .and_then(|b| b.values.first())
                .and_then(|v| match v {
                    VCardValue::PartialDateTime(d) => date(d),
                    v => Some(text(v)).filter(|t| !t.is_empty()),
                }),
        })
    }
}

/// A list of people, also as Apple writes it into older cards.
fn is_group(card: &VCard) -> bool {
    let apple = VCardProperty::Other("X-ADDRESSBOOKSERVER-KIND".into());
    let says = |p| card.property(p).and_then(|e| e.values.first());
    [says(&VCardProperty::Kind), says(&apple)]
        .into_iter()
        .flatten()
        .any(|v| match v {
            VCardValue::Kind(k) => *k == VCardKind::Group,
            v => text(v).eq_ignore_ascii_case("group"),
        })
}

fn text(v: &VCardValue) -> String {
    match v {
        VCardValue::Text(t) => t.trim().to_string(),
        VCardValue::Component(parts) => joined(parts.iter().map(|p| p.trim()), ", "),
        _ => String::new(),
    }
}

fn joined<'a>(parts: impl IntoIterator<Item = &'a str>, by: &str) -> String {
    let parts: Vec<_> = parts.into_iter().filter(|p| !p.is_empty()).collect();
    parts.join(by)
}

/// Newer cards write addresses and numbers as links (`tel:+49-421-1`).
fn without(scheme: &str, value: &str) -> String {
    match value.get(..scheme.len()) {
        Some(s) if s.eq_ignore_ascii_case(scheme) => value[scheme.len()..].trim().to_string(),
        _ => value.to_string(),
    }
}

fn address(values: &[VCardValue]) -> String {
    // post office box; extended; street; locality; region; postal code; country
    let at = |i: usize| values.get(i).map(text).unwrap_or_default();
    let town = joined([at(5).as_str(), at(3).as_str()], " ");
    let all = [at(2), at(1), town, at(6)];
    one_line(&joined(all.iter().map(String::as_str), ", "))
}

/// Lines and their spaces as one line: "Marktplatz 1\n28195 Bremen" → "Marktplatz 1, 28195 Bremen".
pub fn one_line(s: &str) -> String {
    s.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .map(|l| l.trim_matches(',').trim().to_string())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn date(d: &PartialDateTime) -> Option<String> {
    let (m, day) = (d.month?, d.day?);
    Some(match d.year {
        Some(y) => format!("{y:04}-{m:02}-{day:02}"),
        None => format!("--{m:02}-{day:02}"),
    })
}

/// The contacts of an account as read, by address book with its tag and per card its ETag, so that
/// the next read lists only books that changed and fetches only cards that are new or changed:
/// address books can hold thousands of cards (Open-Xchange collects every address one wrote to),
/// and reading them whole takes minutes. An app keeps this on disk; its form stays readable.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cards {
    books: HashMap<String, Book>,
    /// Whether they were read at least once.
    pub read: bool,
}

/// address → (ETag, vCard)
type Held = HashMap<String, (Option<String>, String)>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Book {
    tag: Option<String>,
    cards: Held,
}

impl Cards {
    /// Brings them up to date with all address books of the account: a book whose tag is unchanged
    /// is left as it is; of the others the cards are listed (addresses and ETags) and only new or
    /// changed ones fetched, gone ones dropped. A book that fails keeps its cards and is named.
    pub fn refresh(&mut self, account: &Account) -> Result<Vec<Missed>> {
        let (client, home) = account.address_books()?;
        let mut missed = Vec::new();
        let mut now = HashMap::new();
        for book in home.map_or(Ok(Vec::new()), |h| client.collections(&h))? {
            if book.kind != Kind::AddressBook {
                continue;
            }
            let address = book.url.to_string();
            let old = self.books.get(&address).cloned().unwrap_or_default();
            let tag = book.tag();
            if self.read && tag.is_some() && old.tag == tag {
                now.insert(address, old);
                continue;
            }
            let fresh = match fetch(&client, &book.url, &old.cards) {
                Ok(cards) => Book { tag, cards },
                Err(e) => {
                    missed.push(Missed::of(&book, e)?);
                    // asked again next time
                    Book { tag: None, ..old }
                }
            };
            now.insert(address, fresh);
        }
        self.books = now;
        self.read = true;
        Ok(missed)
    }

    /// All of them, by name. This parses every card: keep the result while the cards stay the same.
    pub fn contacts(&self) -> Vec<Contact> {
        let cards = self.books.values().flat_map(|b| b.cards.values());
        let mut all: Vec<_> = cards
            .filter_map(|(_, vcf)| Contact::from_vcard(vcf))
            .collect();
        all.sort_by_cached_key(|c| (c.name.to_lowercase(), c.uid.clone()));
        all
    }

    pub fn len(&self) -> usize {
        self.books.values().map(|b| b.cards.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The cards of one address book, fetching only those not in `old` with the same ETag.
fn fetch(client: &Client, book: &Url, old: &Held) -> std::result::Result<Held, Error> {
    let mut now = HashMap::new();
    let mut wanted = Vec::new();
    for r in client.list(book)? {
        let key = r.url.to_string();
        match old.get(&key) {
            Some((etag, vcf)) if etag.is_some() && *etag == r.etag => {
                now.insert(key, (etag.clone(), vcf.clone()));
            }
            _ => wanted.push(r.url),
        }
    }
    for card in client.get_many(book, Kind::AddressBook, &wanted)? {
        now.insert(card.url.to_string(), (card.etag, card.body));
    }
    Ok(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(lines: &str) -> Option<Contact> {
        Contact::from_vcard(&format!(
            "BEGIN:VCARD\r\nVERSION:4.0\r\n{lines}END:VCARD\r\n"
        ))
    }

    #[test]
    fn a_card_gives_all_that_is_known_of_a_person() {
        let berg = card(
            "UID:urn:uuid:berg\r\nFN:Dr. Berg\r\nORG:Praxis Berg;Zahnmedizin\r\n\
             EMAIL;TYPE=work:praxis@example.org\r\nEMAIL:berg@example.org\r\nEMAIL:berg@example.org\r\n\
             TEL;VALUE=uri;TYPE=cell:tel:+49-421-1\r\nTEL;TYPE=work:0421 2\r\nBDAY:19700301\r\n\
             ADR;TYPE=work:;;Marktplatz 1;Bremen;;28195;\r\n\
             ADR;TYPE=home:;Hinterhaus;Lange Str. 5\\nAufgang B;Oldenburg;;26122;Deutschland\r\n",
        )
        .unwrap();
        assert_eq!(berg.uid.as_deref(), Some("urn:uuid:berg"));
        assert_eq!(
            (berg.name.as_str(), berg.organization.as_str()),
            ("Dr. Berg", "Praxis Berg")
        );
        assert_eq!(berg.emails, ["praxis@example.org", "berg@example.org"]);
        assert_eq!(berg.phones, ["+49-421-1", "0421 2"]);
        assert_eq!(berg.birthday.as_deref(), Some("1970-03-01"));
        assert_eq!(
            berg.addresses,
            [
                "Marktplatz 1, 28195 Bremen",
                "Lange Str. 5, Aufgang B, Hinterhaus, 26122 Oldenburg, Deutschland"
            ]
        );
    }

    #[test]
    fn older_cards_and_birthdays_without_a_year_are_read_too() {
        let old = Contact::from_vcard(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Tom\r\nN:;Tom;;;\r\nitem1.EMAIL;TYPE=INTERNET:tom@example.org\r\n\
             TEL;TYPE=CELL,VOICE:0170 1\r\nBDAY:1990-12-20\r\nEND:VCARD\r\n",
        )
        .unwrap();
        assert_eq!(old.emails, ["tom@example.org"]);
        assert_eq!(old.phones, ["0170 1"]);
        assert_eq!(old.birthday.as_deref(), Some("1990-12-20"));
        assert_eq!(old.uid, None);
        let yearless = card("FN:Tom\r\nBDAY:--0301\r\n").unwrap();
        assert_eq!(yearless.birthday.as_deref(), Some("--03-01"));
    }

    #[test]
    fn a_card_is_called_by_what_it_has_and_a_group_is_nobody() {
        assert_eq!(
            card("FN:\r\nORG:Stadtwerke\r\n").unwrap().name,
            "Stadtwerke"
        );
        assert_eq!(
            card("EMAIL:a@example.org\r\n").unwrap().name,
            "a@example.org"
        );
        assert_eq!(card("TEL:1\r\n"), None);
        assert_eq!(card("KIND:group\r\nFN:Familie\r\n"), None);
        assert_eq!(
            card("X-ADDRESSBOOKSERVER-KIND:group\r\nFN:Familie\r\n"),
            None
        );
        assert!(card("KIND:individual\r\nFN:Lea\r\n").is_some());
        assert_eq!(Contact::from_vcard("nothing"), None);
    }

    /// What Daylet 0.4 wrote.
    #[test]
    fn cards_kept_by_an_earlier_version_are_still_read() {
        let kept = r#"{"books":{"https://dav.example.org/b/":{"tag":"t","cards":{"https://dav.example.org/b/lea.vcf":["\"1\"","BEGIN:VCARD\r\nVERSION:3.0\r\nUID:lea\r\nFN:Lea\r\nEND:VCARD\r\n"]}}},"read":true}"#;
        let cards: Cards = serde_json::from_str(kept).unwrap();
        assert!(cards.read && cards.len() == 1);
        assert_eq!(cards.contacts()[0].uid.as_deref(), Some("lea"));
    }
}
