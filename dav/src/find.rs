//! The tool `find_contact`, the same in every app that reads the address book (`docs/mcp.md`): people
//! to a name, few, and of them only what was asked for. The whole address book never goes out.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::Contact;

pub const NAME: &str = "find_contact";
pub const DESCRIPTION: &str = "People and companies in the user's address book by name, at most 5, best first: \
    id, name and the fields asked for. Ask only for the fields the request needs. `birthday` is YYYY-MM-DD, or \
    --MM-DD without a year. `total` counts all that fit; there is no way to list everybody.";

/// Most people in one answer.
const MOST: usize = 5;
/// Fewest letters of a name, so that nobody pages through the address book.
const FEWEST: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Field {
    Emails,
    Phones,
    Addresses,
    Birthday,
    Organization,
}

/// The arguments of a call.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    pub query: String,
    pub fields: Vec<Field>,
}

/// The JSON schema of [`Ask`].
pub fn input() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": { "type": "string", "description":
                "First name, last name, both, or a company; or a whole e-mail address to learn whose it is." },
            "fields": { "type": "array", "minItems": 1, "items":
                { "type": "string", "enum": ["emails", "phones", "addresses", "birthday", "organization"] } },
        },
        "required": ["query", "fields"],
        "additionalProperties": false,
    })
}

/// The answer to a call. An error is a sentence for the assistant.
pub fn answer(contacts: &[Contact], ask: &Ask) -> Result<Value, String> {
    if ask.fields.is_empty() {
        return Err("name the fields that are needed".into());
    }
    let found = find(contacts, &ask.query)?;
    let mut answer = json!({ "total": found.len() });
    if found.len() > MOST {
        answer["note"] =
            format!("Only the best {MOST}; ask again with more of the name for others.").into();
    }
    let row = |c: &&Contact| row(c, &ask.fields);
    answer["items"] = found.iter().take(MOST).map(row).collect();
    Ok(answer)
}

/// Those whose name or organization has every word of `query`, or the beginning of it; whole words
/// come first. An e-mail address finds only its owners.
pub fn find<'a>(contacts: &'a [Contact], query: &str) -> Result<Vec<&'a Contact>, String> {
    let query = query.trim();
    if query.contains('@') {
        let owns = |c: &&Contact| c.emails.iter().any(|e| e.eq_ignore_ascii_case(query));
        return Ok(contacts.iter().filter(owns).collect());
    }
    let wanted = words(query);
    if wanted.iter().map(|w| w[0].chars().count()).sum::<usize>() < FEWEST {
        return Err(format!("a name needs at least {FEWEST} letters"));
    }
    let mut found: Vec<(usize, &Contact)> = contacts
        .iter()
        .filter_map(|c| Some((distance(c, &wanted)?, c)))
        .collect();
    // Stable: the same distance stays in the order of the address book.
    found.sort_by_key(|(d, _)| *d);
    Ok(found.into_iter().map(|(_, c)| c).collect())
}

/// How many of the words are only beginnings, or stand in the organization; none if one is missing.
fn distance(c: &Contact, wanted: &[[String; 2]]) -> Option<usize> {
    let (name, organization) = (words(&c.name), words(&c.organization));
    let has = |all: &[[String; 2]], w: &[String; 2], whole: bool| {
        all.iter().flatten().any(|there| {
            w.iter().any(|w| {
                if whole {
                    there == w
                } else {
                    there.starts_with(w.as_str())
                }
            })
        })
    };
    wanted
        .iter()
        .map(|w| {
            [
                (&name, true),
                (&name, false),
                (&organization, true),
                (&organization, false),
            ]
            .iter()
            .position(|(all, whole)| has(all, w, *whole))
        })
        .sum()
}

/// The words in lower case, each without accents and with `ä` as `ae`: "Müller" is found by
/// "Muller" and by "Mueller".
fn words(text: &str) -> Vec<[String; 2]> {
    let text = text.to_lowercase();
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| [plain(w, false), plain(w, true)])
        .collect()
}

fn plain(word: &str, long: bool) -> String {
    let mut out = String::new();
    for c in word.chars() {
        match c {
            'ä' | 'ö' | 'ü' if long => {
                out.push(match c {
                    'ä' => 'a',
                    'ö' => 'o',
                    _ => 'u',
                });
                out.push('e');
            }
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ą' => out.push('a'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'è' | 'é' | 'ê' | 'ë' | 'ę' | 'ě' => out.push('e'),
            'ğ' => out.push('g'),
            'ì' | 'í' | 'î' | 'ï' | 'ı' => out.push('i'),
            'ł' => out.push('l'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => out.push('o'),
            'ř' => out.push('r'),
            'ś' | 'š' | 'ş' => out.push('s'),
            'ß' => out.push_str("ss"),
            'ù' | 'ú' | 'û' | 'ü' | 'ů' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ź' | 'ż' | 'ž' => out.push('z'),
            c => out.push(c),
        }
    }
    out
}

fn row(c: &Contact, fields: &[Field]) -> Value {
    let mut row = json!({ "name": c.name });
    if let Some(uid) = &c.uid {
        row["id"] = uid.clone().into();
    }
    for field in fields {
        let (name, value) = match field {
            Field::Emails => ("emails", json!(c.emails)),
            Field::Phones => ("phones", json!(c.phones)),
            Field::Addresses => ("addresses", json!(c.addresses)),
            Field::Birthday => ("birthday", json!(c.birthday)),
            Field::Organization => ("organization", json!(c.organization)),
        };
        // An empty field is left out.
        if !value.is_null() && value != "" && value != json!([]) {
            row[name] = value;
        }
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(uid: &str, name: &str, organization: &str) -> Contact {
        Contact {
            uid: Some(uid.into()),
            name: name.into(),
            organization: organization.into(),
            emails: vec![format!("{uid}@example.org")],
            phones: vec!["0421 1".into()],
            birthday: None,
            addresses: vec![],
        }
    }

    fn book() -> Vec<Contact> {
        vec![
            person("1", "Annalena Weiß", ""),
            person("2", "Anna Müller", "Praxis Berg"),
            person("3", "Jörg Berg", ""),
            person("4", "Hanna Şahin", ""),
        ]
    }

    #[test]
    fn a_name_is_found_however_it_is_written() {
        let book = book();
        let ids = |q: &str| -> Vec<&str> {
            let found = find(&book, q).unwrap();
            found.iter().filter_map(|c| c.uid.as_deref()).collect()
        };
        assert_eq!(ids("anna"), ["2", "1"], "the whole word first");
        for q in ["Müller", "mueller", "Muller, Anna", "ANNA mül", "Mu Praxis"] {
            assert_eq!(ids(q), ["2"], "{q}");
        }
        assert_eq!(ids("Joerg"), ["3"]);
        assert_eq!(ids("weiss"), ["1"]);
        assert_eq!(ids("sahin"), ["4"]);
        assert_eq!(ids("berg"), ["3", "2"], "a name before a company");
        assert_eq!(ids("Anna Berger"), [""; 0]);
        assert_eq!(ids("3@EXAMPLE.org"), ["3"]);
        assert_eq!(ids("@example.org"), [""; 0], "no way to list everybody");
    }

    #[test]
    fn only_what_was_asked_for_goes_out() {
        let ask: Ask =
            serde_json::from_value(json!({ "query": "Jörg", "fields": ["phones", "birthday"] }))
                .unwrap();
        assert_eq!(
            answer(&book(), &ask).unwrap(),
            json!({ "total": 1, "items": [{ "id": "3", "name": "Jörg Berg", "phones": ["0421 1"] }] })
        );
        let none = Ask {
            fields: vec![],
            ..ask
        };
        assert!(answer(&book(), &none).is_err());
        let unknown = json!({ "query": "Jörg", "fields": ["notes"] });
        assert!(serde_json::from_value::<Ask>(unknown).is_err());
    }

    #[test]
    fn never_the_whole_address_book() {
        let many: Vec<_> = (0..40)
            .map(|n| person(&n.to_string(), "Anna", ""))
            .collect();
        let ask = |query: &str| Ask {
            query: query.into(),
            fields: vec![Field::Emails],
        };
        let got = answer(&many, &ask("anna")).unwrap();
        assert_eq!(
            (&got["total"], got["items"].as_array().unwrap().len()),
            (&json!(40), MOST)
        );
        assert!(got["note"].is_string());
        for short in ["", " ", "a", "*", "."] {
            assert!(answer(&many, &ask(short)).is_err(), "{short:?}");
        }
    }
}
