//! The access to an account, found from what the user typed, and its calendars and address books.

use serde::{Deserialize, Serialize};

use crate::providers::Provider;
use crate::{Client, Collection, Error, Result, Url};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// `https://dav.example.org/` or a deeper path.
    pub address: String,
    /// Where the address books are, if not at `address` (a provider with a CardDAV server of its
    /// own).
    pub contacts: Option<String>,
    pub user: String,
    /// Never written along: it belongs into the keyring.
    #[serde(skip)]
    pub password: String,
}

/// Without the password, so it never ends up in a log.
impl std::fmt::Debug for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Account({} at {})", self.user, self.address)
    }
}

impl Account {
    /// Tries the servers of the provider if one is known, else the [`addresses`] for what the user
    /// typed, until `attempt` succeeds at one: a sign-in, or the first read.
    pub fn find<T>(
        typed: &str,
        provider: Option<&Provider>,
        user: &str,
        password: &str,
        attempt: impl Fn(&Account) -> Result<T>,
    ) -> Result<(Account, T)> {
        let (addresses, contacts) = match provider {
            Some(p) => (vec![p.caldav.url.clone()], p.contacts().map(String::from)),
            None => (addresses(typed), None),
        };
        let mut failed: Option<Error> = None;
        for address in addresses {
            let account = Account {
                address,
                contacts: contacts.clone(),
                user: user.into(),
                password: password.into(),
            };
            match attempt(&account) {
                Ok(found) => return Ok((account, found)),
                // the right server, the wrong password
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                // a host that does not exist says less than one that answered
                Err(e) => {
                    if !matches!(e, Error::Network(_)) || failed.is_none() {
                        failed = Some(e);
                    }
                }
            }
        }
        Err(failed.unwrap_or_else(|| Error::Address(typed.into())))
    }

    /// The server of the calendars, and where they are; `None` if the account has none.
    pub fn calendars(&self) -> Result<(Client, Option<Url>)> {
        let client = Client::new(&self.address, &self.user, &self.password)?;
        let home = client.discover()?.calendars;
        Ok((client, home))
    }

    /// The server of the address books, and where they are; `None` if the account has none.
    pub fn address_books(&self) -> Result<(Client, Option<Url>)> {
        let at = self.contacts.as_ref().unwrap_or(&self.address);
        let client = Client::new(at, &self.user, &self.password)?;
        let home = client.discover()?.address_books;
        Ok((client, home))
    }
}

/// The addresses to try for what the user typed: as it is if it names a scheme, else over https,
/// for a bare domain also its usual `dav.` host. Of an e-mail address the domain counts. A name and
/// a password within the address are dropped: they have their own fields.
pub fn addresses(typed: &str) -> Vec<String> {
    let typed = typed.trim();
    if typed.contains("://") {
        let plain = Url::parse(typed).ok().and_then(|mut u| {
            u.set_username("").ok()?;
            u.set_password(None).ok()?;
            Some(u.to_string())
        });
        return vec![plain.unwrap_or_else(|| typed.into())];
    }
    let host = typed.rsplit('@').next().unwrap_or(typed);
    if host.is_empty() {
        return Vec::new();
    }
    let mut all = vec![format!("https://{host}")];
    if !host.contains(['/', ':']) && !host.starts_with("dav.") {
        all.push(format!("https://dav.{host}"));
    }
    all
}

/// A calendar or address book that did not answer this time, by its name. The rest of the read went
/// through, and what it held before is kept.
#[derive(Debug)]
pub struct Missed {
    pub name: String,
    pub error: Error,
}

impl Missed {
    /// Only a refused sign-in fails a whole read; any other error is that of the one collection.
    pub fn of(collection: &Collection, error: Error) -> Result<Self> {
        match error {
            Error::Unauthorized => Err(error),
            error => Ok(Self {
                name: collection.label(),
                error,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_becomes_addresses_to_try() {
        assert_eq!(
            addresses(" example.org "),
            ["https://example.org", "https://dav.example.org"]
        );
        assert_eq!(addresses("ich@example.org"), addresses("example.org"));
        assert_eq!(addresses("example.org/dav/"), ["https://example.org/dav/"]);
        assert_eq!(
            addresses("https://ich:geheim@dav.example.org/"),
            ["https://dav.example.org/"]
        );
        assert!(addresses("  ").is_empty());
    }

    #[test]
    fn the_password_is_neither_shown_nor_written() {
        let account = Account {
            address: "https://dav.example.org/".into(),
            contacts: None,
            user: "anna".into(),
            password: "geheim".into(),
        };
        assert!(!format!("{account:?}").contains("geheim"));
        assert!(!serde_json::to_string(&account).unwrap().contains("geheim"));
    }

    #[test]
    fn the_first_address_that_works_is_kept_and_a_wrong_password_ends_the_search() {
        let find = |attempt: &dyn Fn(&Account) -> Result<()>| {
            Account::find("ich@example.org", None, "ich", "x", attempt)
        };
        let (account, ()) = find(&|a| match a.address.contains("dav.") {
            true => Ok(()),
            false => Err(Error::Network("no host".into())),
        })
        .unwrap();
        assert_eq!(account.address, "https://dav.example.org");
        let tried = std::cell::Cell::new(0);
        let refused = find(&|_| {
            tried.set(tried.get() + 1);
            Err(Error::Unauthorized)
        });
        assert!(matches!(refused, Err(Error::Unauthorized)) && tried.get() == 1);
        // what a server answered says more than a host that is not there
        let failed = find(&|a| match a.address.contains("dav.") {
            true => Err(Error::Network("no host".into())),
            false => Err(Error::NotFound("calendars".into())),
        });
        assert!(matches!(failed, Err(Error::NotFound(_))));
    }
}
