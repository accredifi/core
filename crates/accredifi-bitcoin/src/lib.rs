//! Bitcoin address parsing, public derivation, and signature verification.
//!
//! This crate does not sign messages, store keys, or make network requests.
//!
//! # Examples
//!
//! ```
//! use accredifi_bitcoin::{Address, AddressType, Network};
//!
//! let address = Address::parse(
//!     "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
//!     Network::Bitcoin,
//! )?;
//! assert_eq!(address.address_type(), AddressType::P2wpkh);
//! # Ok::<(), accredifi_bitcoin::Error>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod address;
mod derive;
mod error;
mod network;
mod script;
mod verify;
mod xpub;

use bitcoin::secp256k1::{Secp256k1, VerifyOnly};
use std::sync::OnceLock;

pub use address::{Address, AddressType};
pub use derive::derive_address;
pub use error::{Error, Result};
pub use network::Network;
pub use script::{Branch, ScriptType};
pub use verify::{
    Timelock, Verification, VerificationMethod, verify_address_signature, verify_bip322,
    verify_derived_membership, verify_legacy,
};
pub use xpub::{ExtendedKeyEncoding, ExtendedPublicKey};

pub(crate) fn secp_verify() -> &'static Secp256k1<VerifyOnly> {
    static SECP: OnceLock<Secp256k1<VerifyOnly>> = OnceLock::new();
    SECP.get_or_init(Secp256k1::verification_only)
}
