# accredifi-core

Privacy-preserving Bitcoin and Ethereum verification primitives.

This crate is the facade over [`accredifi-bitcoin`](https://crates.io/crates/accredifi-bitcoin) and [`accredifi-ethereum`](https://crates.io/crates/accredifi-ethereum). It re-exports those APIs and adds chain-agnostic challenge helpers. Callers supply addresses, keys, signatures, and challenge timestamps. The library does not issue challenges, store replay state, sign messages, or make network requests.

A valid signature proves control of one address for one message. It does not prove exclusive ownership, whole-wallet control, or funds.

## Install

```toml
[dependencies]
accredifi-core = "0.1.0"
```

## Example

```rust
use accredifi_core::{
    derive_address, verify_address_signature, Address, Branch, ExtendedPublicKey, Network,
    ScriptType, VerificationMethod,
};

fn verify_child(
    account_xpub: &str,
    address: &str,
    message: &str,
    signature: &str,
) -> accredifi_core::Result<()> {
    let network = Network::Bitcoin;
    let account = ExtendedPublicKey::parse(account_xpub, network)?;
    let derived = derive_address(&account, Branch::Receive, 0, ScriptType::P2wpkh, network)?;
    let parsed = Address::parse(address, network)?;
    if derived.as_str() != parsed.as_str() {
        return Err(accredifi_core::Error::Bitcoin(
            accredifi_core::BitcoinError::AddressMismatch,
        ));
    }
    verify_address_signature(&parsed, message, signature, VerificationMethod::Legacy)?;
    Ok(())
}
```

Verification methods are explicit. The library never tries BIP-322 and then falls back to legacy verification. SLIP-132 prefixes are encodings only. Script type is always an explicit caller input.

## Challenges

Core can construct a canonical UTF-8 challenge and check domain, audience, purpose, chain, network, optional address, and expiry against a caller-supplied timestamp. Single-use enforcement is the consuming application's job.

## Documentation

- API: [docs.rs/accredifi-core](https://docs.rs/accredifi-core)
- Repository: [github.com/Accredifi/core](https://github.com/Accredifi/core)

## Licence

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
