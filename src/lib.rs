#![no_std]

mod errors;
mod events;
mod split;
mod stream;
mod types;

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

use errors::Error;
use split as split_mod;
use types::{Recipient, SplitConfig};

#[contract]
pub struct SplitShortyContract;

#[contractimpl]
impl SplitShortyContract {
    // ── Split Pool ────────────────────────────────────────────────────────────

    /// Create a new pull-based split pool.
    ///
    /// * `admin`      – address that is authorised to manage the pool.
    /// * `recipients` – list of `{ address, bps }` entries; bps must sum to 10 000.
    ///
    /// Returns the newly assigned `split_id`.
    pub fn create_split(
        env: Env,
        admin: Address,
        recipients: Vec<Recipient>,
    ) -> Result<u64, Error> {
        split_mod::create_split(&env, admin, recipients)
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
    ) -> Result<(), Error> {
        split_mod::deposit(&env, split_id, token, amount, depositor)
    }

    /// Pull-claim the caller's accumulated share of `token` from pool `split_id`.
    ///
    /// Returns the amount transferred.
    pub fn claim(
        env: Env,
        split_id: u64,
        token: Address,
        recipient: Address,
    ) -> Result<i128, Error> {
        split_mod::claim(&env, split_id, token, recipient)
    }

    /// Return the split configuration (admin + recipients list).
    pub fn get_split(env: Env, split_id: u64) -> Result<SplitConfig, Error> {
        split_mod::get_split(&env, split_id)
    }

    /// Return the amount currently claimable by `recipient` for `token` in pool `split_id`.
    pub fn get_claimable(
        env: Env,
        split_id: u64,
        token: Address,
        recipient: Address,
    ) -> Result<i128, Error> {
        split_mod::get_claimable(&env, split_id, token, recipient)
    }
}

#[cfg(test)]
mod tests;
