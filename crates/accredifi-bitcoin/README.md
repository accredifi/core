# accredifi-bitcoin

Bitcoin address parsing, public derivation, and signature verification for Accredifi Core.

This crate parses addresses and extended public keys, derives public receive and change addresses, verifies explicit Bitcoin signatures, and checks derived-address membership. It does not sign messages, store keys, or make network requests.

Most applications should depend on [`accredifi-core`](https://crates.io/crates/accredifi-core), which re-exports this API.

## Install

```toml
[dependencies]
accredifi-bitcoin = "0.1.0"
```

## Example

```rust
use accredifi_bitcoin::{Address, AddressType, Network};

fn main() -> accredifi_bitcoin::Result<()> {
    let address = Address::parse("bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4", Network::Bitcoin)?;
    assert_eq!(address.address_type(), AddressType::P2wpkh);
    Ok(())
}
```

Verification methods are explicit. Callers must name `legacy` or `bip322`. The library never tries one method and then falls back to the other.

## Documentation

- API: [docs.rs/accredifi-bitcoin](https://docs.rs/accredifi-bitcoin)
- Repository: [github.com/Accredifi/core](https://github.com/Accredifi/core)

## Licence

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
