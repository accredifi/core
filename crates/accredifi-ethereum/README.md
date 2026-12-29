# accredifi-ethereum

Ethereum EIP-55 address validation and EIP-191 `personal_sign` verification for Accredifi Core.

This crate does not sign messages, store keys, query chain state (including EIP-1271 smart-contract wallets), or make network requests.

Most applications should depend on [`accredifi-core`](https://crates.io/crates/accredifi-core), which re-exports this API.

## Install

```toml
[dependencies]
accredifi-ethereum = "0.1.0"
```

## Example

```rust
use accredifi_ethereum::Address;

fn main() -> accredifi_ethereum::Result<()> {
    let address = Address::parse("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed")?;
    assert_eq!(address.as_str(), "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
    Ok(())
}
```

## Documentation

- API: [docs.rs/accredifi-ethereum](https://docs.rs/accredifi-ethereum)
- Repository: [github.com/Accredifi/core](https://github.com/Accredifi/core)

## Licence

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
