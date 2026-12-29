//! Privacy-preserving verification primitives for Accredifi Core.
//!
//! This crate re-exports Bitcoin and Ethereum verification APIs and adds
//! chain-agnostic challenge helpers. It does not issue challenges, store replay
//! state, or make network requests.
//!
//! # Examples
//!
//! ```
//! use accredifi_core::{build_challenge, parse_challenge, ChallengeParams};
//!
//! let message = build_challenge(&ChallengeParams {
//!     domain: "verify.example".to_owned(),
//!     audience: "wallet-app".to_owned(),
//!     purpose: "wallet-control".to_owned(),
//!     chain: "bitcoin".to_owned(),
//!     network: "bitcoin".to_owned(),
//!     address: None,
//!     expires_at: 1_800_000_000,
//!     nonce: [0x11; 32],
//! })?;
//!
//! let challenge = parse_challenge(&message)?;
//! assert_eq!(challenge.domain, "verify.example");
//! # Ok::<(), accredifi_core::Error>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod challenge;
mod error;

/// Bitcoin verification primitives.
pub use accredifi_bitcoin as bitcoin;
/// Ethereum verification primitives.
pub use accredifi_ethereum as ethereum;

pub use accredifi_bitcoin::{
    Address, AddressType, Branch, Error as BitcoinError, ExtendedKeyEncoding, ExtendedPublicKey,
    Network, ScriptType, Timelock, Verification, VerificationMethod, derive_address,
    verify_address_signature, verify_bip322, verify_derived_membership, verify_legacy,
};
pub use accredifi_ethereum::{
    Address as EthereumAddress, Error as EthereumError, Verification as EthereumVerification,
    VerificationMethod as EthereumVerificationMethod,
    verify_address_signature as verify_ethereum_signature, verify_personal_sign,
};
pub use challenge::{
    Challenge, ChallengeExpectation, ChallengeParams, build_challenge, generate_nonce,
    parse_challenge, validate_challenge,
};
pub use error::{Error, Result};
