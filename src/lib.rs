#![no_std]

mod errors;
mod events;
mod split;
mod stream;
mod types;

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

use split as split_mod;
use stream as stream_mod;
use types::{Recipient, SplitConfig, StreamConfig};

#[contract]
pub struct SplitShortyContract;

#[contractimpl]
impl SplitShortyContract {
    // ── Split Pool ────────────────────────────────────────────────────────────

    /// Create a new pull-based split pool.
    ///
    /// `recipients` must be a non-empty list of `{ address, bps }` entries
    /// whose basis-point weights sum to exactly 10 000.
    ///
    /// Returns the newly assigned `split_id`.
    pub fn create_split(env: Env, admin: Address, recipients: Vec<Recipient>) -> u64 {
        split_mod::create_split(&env, admin, recipients)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Deposit `amount` of `token` into split pool `split_id`.
    ///
    /// Any address may deposit; auth is required from `depositor`.
    pub fn deposit(
        env: Env,
        split_id: u64,
        token: Address,
        amount: i128,
        depositor: Address,
    ) {
        split_mod::deposit(&env, split_id, token, amount, depositor)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Pull-claim the caller's accumulated share of `token` from pool `split_id`.
    ///
    /// Returns the amount transferred.
    pub fn claim(env: Env, split_id: u64, token: Address, recipient: Address) -> i128 {
        split_mod::claim(&env, split_id, token, recipient)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Return the split configuration (admin + recipients list).
    pub fn get_split(env: Env, split_id: u64) -> SplitConfig {
        split_mod::get_split(&env, split_id)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Return the amount currently claimable by `recipient` for `token` in pool `split_id`.
    pub fn get_claimable(env: Env, split_id: u64, token: Address, recipient: Address) -> i128 {
        split_mod::get_claimable(&env, split_id, token, recipient)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    // ── Streaming Engine ──────────────────────────────────────────────────────

    /// Lock `total_amount` of `token` from `sender` into a new time-vested stream.
    ///
    /// Linear second-by-second vesting begins at `start_time`, tokens are locked
    /// until `cliff_time`, and vesting completes at `end_time`.
    ///
    /// Returns the newly assigned `stream_id`.
    pub fn create_stream(
        env: Env,
        sender: Address,
        recipient: Address,
        token: Address,
        total_amount: i128,
        start_time: u64,
        cliff_time: u64,
        end_time: u64,
    ) -> u64 {
        stream_mod::create_stream(
            &env, sender, recipient, token, total_amount,
            start_time, cliff_time, end_time,
        )
        .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Return the amount currently claimable from stream `stream_id`
    /// (vested minus already claimed).
    pub fn vested_balance(env: Env, stream_id: u64) -> i128 {
        stream_mod::vested_balance(&env, stream_id)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Claim all currently claimable tokens from stream `stream_id`.
    ///
    /// Only the stream recipient may call this. Returns the amount transferred.
    pub fn claim_stream(env: Env, stream_id: u64, recipient: Address) -> i128 {
        stream_mod::claim_stream(&env, stream_id, recipient)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Cancel the stream, settling vested tokens to the recipient and refunding
    /// unvested tokens to the sender.
    ///
    /// Only the stream sender may cancel.
    pub fn cancel_stream(env: Env, stream_id: u64, sender: Address) {
        stream_mod::cancel_stream(&env, stream_id, sender)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Return the stream configuration.
    pub fn get_stream(env: Env, stream_id: u64) -> StreamConfig {
        stream_mod::get_stream(&env, stream_id)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }
}

#[cfg(test)]
mod tests;
