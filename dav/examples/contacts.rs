//! Reads the contacts of an account and says how many there are and what is known of the first ones.
//!
//!     DAV_PASSWORD=… cargo run -p bespex-dav --example contacts -- anna@mailbox.org

use bespex_dav::providers::Providers;
use bespex_dav::{Account, Cards};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let typed = args.next().ok_or("an e-mail address or a server")?;
    let password = std::env::var("DAV_PASSWORD").map_err(|_| "DAV_PASSWORD is not set")?;
    let list = Providers::load(None).current();
    let provider = list.find(&typed);
    // the login name, if it is not the address
    let user = args
        .next()
        .or_else(|| provider?.user_for(&typed))
        .unwrap_or_else(|| typed.clone());

    let (account, cards) = Account::find(&typed, provider, &user, &password, |account| {
        let mut cards = Cards::default();
        for missed in cards.refresh(account)? {
            eprintln!("{}: {}", missed.name, missed.error);
        }
        Ok(cards)
    })?;
    println!("{} cards at {}", cards.len(), account.address);
    for c in cards.contacts().iter().take(5) {
        println!(
            "{}: {} e-mail, {} phone, {} postal, birthday {}",
            c.name,
            c.emails.len(),
            c.phones.len(),
            c.addresses.len(),
            c.birthday.as_deref().unwrap_or("not known")
        );
    }
    Ok(())
}
