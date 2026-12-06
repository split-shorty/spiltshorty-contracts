#![no_std]

mod errors;
mod events;
mod split;
mod stream;
mod types;

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

use split as split_mod;
use types::{Recipient, SplitConfig};

#[contract]
pub struct SplitShortyContract;

#[contractimpl]
impl SplitShortyContract {
    // ── Split Pool ────────────────────────────────────────────────────────────

    /// Create a new pull-based split pool.
    ///
    /// * `admin`      – address authorised to manage the pool.
    /// * `recipients` – list of `{ address, bps }` entries; bps must sum to 10 000.
    ///
    /// Returns the newly assigned `split_id`.
    pub fn create_split(env: Env, admin: Address, recipients: Vec<Recipient>) -> u64 {
        split_mod::create_split(&env, admin, recipients)
            .unwrap_or_else(|e| panic!("{:?}", e))
    }

    /// Deposit `amount` of `token` into split pool `split_id`.
    ///
    /// Any address may deposit. Requires auth from `depositor`.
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
}

#[cfg(test)]
mod tests;
