use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    // ── General ──────────────────────────────────────────────────────────────
    /// Caller is not the split/stream admin.
    Unauthorized = 1,
    /// The requested split or stream does not exist.
    NotFound = 2,

    // ── Split validation ─────────────────────────────────────────────────────
    /// Recipient list is empty.
    NoRecipients = 10,
    /// Recipient list exceeds the maximum allowed length (50).
    TooManyRecipients = 11,
    /// Basis-point weights do not sum to exactly 10 000.
    InvalidWeightSum = 12,
    /// An individual weight is zero.
    ZeroWeight = 13,
    /// Two or more recipients share the same address.
    DuplicateRecipient = 14,
    /// Deposit amount is zero.
    ZeroDeposit = 15,
    /// Nothing is claimable by this recipient for this token.
    NothingToClaim = 16,

    // ── Stream validation ─────────────────────────────────────────────────────
    /// Stream amount is zero.
    ZeroAmount = 20,
    /// cliff_time is before start_time.
    InvalidCliff = 21,
    /// end_time is not after start_time.
    InvalidEndTime = 22,
    /// Stream has already been fully claimed or cancelled.
    StreamEnded = 23,
}
