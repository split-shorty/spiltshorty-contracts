# splitshorty-contracts

Soroban smart contracts for **Split Shorty** — a Continuous Revenue Splitting &
Time-Vested Streaming Router on Stellar.

> Part of the [Split Shorty](https://github.com/split-shorty) GitHub Organization.
> See also: [splitshorty-backend](https://github.com/split-shorty/splitshorty-backend) ·
> [splitshorty-frontend](https://github.com/split-shorty/splitshorty-frontend)

---

## Overview

Two programmable treasury primitives, both supporting any Stellar Asset Contract
(SAC) token — USDC, XLM, or any custom asset:

### 1 · Instant Multi-Way Split Pool

Pull-based revenue sharing for open-source teams and DAOs.

| Function | Description |
|---|---|
| `create_split(admin, recipients)` | Create a pool; `recipients` is a list of `{address, bps}` with weights summing to 10 000 (100%). Returns `split_id`. |
| `deposit(split_id, token, amount, depositor)` | Anyone can deposit any amount of any token. O(1) — no per-recipient loops. |
| `claim(split_id, token, recipient)` | Pull your accumulated share out. Returns amount transferred. |
| `get_split(split_id)` | Read the pool config. |
| `get_claimable(split_id, token, recipient)` | Preview claimable amount without transacting. |

**Basis-point arithmetic:** Each recipient's entitlement is
`total_deposited × bps / 10 000`. Integer division means up to 1 stroop of
rounding dust may remain in the contract per deposit — this is intentional and
acceptable.

### 2 · Continuous Time-Vested Stream

Second-by-second linear vesting with cliff support — built for contributor
grants and DAO payroll.

| Function | Description |
|---|---|
| `create_stream(sender, recipient, token, total_amount, start_time, cliff_time, end_time)` | Lock tokens; returns `stream_id`. |
| `vested_balance(stream_id)` | Returns currently claimable amount (vested − claimed). |
| `claim_stream(stream_id, recipient)` | Recipient claims all currently vested tokens. |
| `cancel_stream(stream_id, sender)` | Sender cancels: vested tokens go to recipient, unvested refunded to sender. |
| `get_stream(stream_id)` | Read stream config and state. |

**Vesting formula:** `vested = total_amount × (now − start_time) / (end_time − start_time)`

Tokens are locked (not claimable) until `cliff_time`. After `end_time`, the
full `total_amount` is claimable.

---

## Repository Structure

```
splitshorty-contracts/
├── src/
│   ├── lib.rs        # Contract entry point and public ABI
│   ├── types.rs      # Storage types: SplitConfig, SplitAccounting, StreamConfig, DataKey
│   ├── errors.rs     # Typed error codes via #[contracterror]
│   ├── events.rs     # Structured events via #[contractevent] (soroban-sdk v30)
│   ├── split.rs      # Split pool logic
│   ├── stream.rs     # Streaming engine logic
│   └── tests.rs      # 30 unit tests
├── scripts/
│   └── deploy_testnet.sh   # Build + deploy to Stellar Testnet
├── deployments/
│   └── testnet.json.example
├── Cargo.toml
├── Cargo.lock
└── rust-toolchain.toml     # Pins Rust 1.91
```

---

## Prerequisites

| Tool | Version | Install |
|---|---|---|
| Rust | 1.91+ | `rustup update` |
| `wasm32-unknown-unknown` target | — | `rustup target add wasm32-unknown-unknown` |
| `stellar-cli` | v22+ | [Stellar CLI docs](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli) |

---

## Local Development

```bash
# Run all 30 unit tests
cargo test

# Check compilation (no test binary)
cargo check

# Build release WASM (requires stellar-cli)
stellar contract build
```

---

## Testnet Deployment

1. Fund a Testnet account at [Stellar Laboratory](https://laboratory.stellar.org/#account-creator?network=test).
2. Export your secret key:
   ```bash
   export DEPLOYER_SECRET=S...
   ```
3. Run the deploy script:
   ```bash
   chmod +x scripts/deploy_testnet.sh
   ./scripts/deploy_testnet.sh
   ```
4. The contract ID is saved to `deployments/testnet.json` and printed to stdout.

---

## Events

All contract state changes emit structured Soroban events readable by the
[splitshorty-backend](https://github.com/split-shorty/splitshorty-backend) indexer:

| Event | Topics | Data |
|---|---|---|
| `SplitCreated` | `["split", "created"]` | `split_id`, `admin`, `recipient_count` |
| `SplitDeposited` | `["split", "deposited"]` | `split_id`, `token`, `depositor`, `amount` |
| `SplitClaimed` | `["split", "claimed"]` | `split_id`, `token`, `recipient`, `amount` |
| `StreamCreated` | `["stream", "created"]` | `stream_id`, `sender`, `recipient`, `token`, `total_amount` |
| `StreamClaimed` | `["stream", "claimed"]` | `stream_id`, `recipient`, `amount` |
| `StreamCancelled` | `["stream", "cancelled"]` | `stream_id`, `vested_to_recipient`, `refund_to_sender` |

---

## Security Notes

- **Re-entrancy:** All state is written before external token transfers (checks-effects-interactions pattern throughout).
- **Authorization:** Every mutating function calls `address.require_auth()` before any state change.
- **Storage TTL:** Both split and stream entries extend their persistent storage TTL (`~30 days`) on every write to prevent premature expiry.
- **Integer overflow:** All arithmetic uses `checked_mul` or stays within safe i128 bounds.

---

## License

MIT — see [LICENSE](LICENSE).
