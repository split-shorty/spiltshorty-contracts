use soroban_sdk::{contracttype, Address, Map, Vec};

// ── Split ─────────────────────────────────────────────────────────────────────

/// A single recipient entry stored inside a SplitConfig.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Recipient {
    pub address: Address,
    /// Basis points (1 = 0.01 %; sum across all recipients must be 10 000).
    pub bps: u32,
}

/// The immutable configuration for a split pool, written once at creation.
#[contracttype]
#[derive(Clone, Debug)]
pub struct SplitConfig {
    pub admin: Address,
    pub recipients: Vec<Recipient>,
}

/// Per-token accounting ledger for a split pool.
/// Key: (split_id, token_address)
/// Value: SplitAccounting
#[contracttype]
#[derive(Clone, Debug, Default)]
pub struct SplitAccounting {
    /// Total amount ever deposited into this pool for this token.
    pub total_deposited: i128,
    /// Cumulative amount already claimed, keyed by recipient address.
    pub claimed: Map<Address, i128>,
}

// ── Stream ────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug)]
pub struct StreamConfig {
    pub sender: Address,
    pub recipient: Address,
    pub token: Address,
    /// Total tokens locked in the stream.
    pub total_amount: i128,
    /// Ledger timestamp when vesting begins.
    pub start_time: u64,
    /// Tokens are locked (not claimable) until this timestamp.
    pub cliff_time: u64,
    /// Vesting completes at this timestamp.
    pub end_time: u64,
    /// Cumulative amount already claimed by the recipient.
    pub claimed_amount: i128,
    /// True once the stream is cancelled or fully claimed.
    pub is_ended: bool,
}

// ── Storage keys ──────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    // u64 split_id  → SplitConfig
    SplitConfig(u64),
    // (split_id, token) → SplitAccounting
    SplitAccounting(u64, Address),
    // Global split counter
    SplitCount,

    // u64 stream_id → StreamConfig
    StreamConfig(u64),
    // Global stream counter
    StreamCount,
}
