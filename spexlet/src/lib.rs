//! How the Spexlets (Daylet, Maillet, Tasqlet, Spex) talk to each other and to assistants. The
//! contract is described in `docs/interop.md` and `docs/mcp.md` of the kit.
//!
//! - [`place`]: where sockets and shared files are.
//! - [`instance`]: one running app, reachable over its socket.
//! - [`tools`]: what an app offers, and to whom.
//! - [`sibling`]: find, start and ask another app.
//! - [`accounts`]: accounts one app has set up and another may offer to use.
//! - [`mcp`]: the tools for assistants of others.

pub mod accounts;
pub mod instance;
#[cfg(feature = "mcp")]
pub mod mcp;
pub mod place;
pub mod sibling;
pub mod tools;

pub use instance::{Failure, Gone, Instance, Start};
pub use sibling::{Sibling, Trouble};
