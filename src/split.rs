use soroban_sdk::{token, Address, Env, Map, Vec};

use crate::errors::Error;
use crate::events;
use crate::types::{DataKey, Recipient, SplitAccounting, SplitConfig};

// ── Constants ─────────────────────────────────────────────────────────────────

pub const BASIS_POINTS_TOTAL: u32 = 10_000;
pub const MAX_RECIPIENTS: u32 = 50;
/// Persistent storage TTL extension in ledgers (~30 days at 5s/ledger).
pub const SPLIT_TTL_LEDGERS: u32 = 518_400;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn load_config(env: &Env, split_id: u64) -> Result<SplitConfig, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::SplitConfig(split_id))
        .ok_or(Error::NotFound)
}

fn load_accounting(env: &Env, split_id: u64, token: &Address) -> SplitAccounting {
    env.storage()
        .persistent()
        .get(&DataKey::SplitAccounting(split_id, token.clone()))
        .unwrap_or_else(|| SplitAccounting {
            total_deposited: 0,
            claimed: Map::new(env),
        })
}

fn save_accounting(env: &Env, split_id: u64, token: &Address, accounting: &SplitAccounting) {
    env.storage().persistent().set(
        &DataKey::SplitAccounting(split_id, token.clone()),
        accounting,
    );
    env.storage().persistent().extend_ttl(
        &DataKey::SplitAccounting(split_id, token.clone()),
        SPLIT_TTL_LEDGERS,
        SPLIT_TTL_LEDGERS,
    );
}

fn next_split_id(env: &Env) -> u64 {
    let count: u64 = env
        .storage()
        .persistent()
        .get(&DataKey::SplitCount)
        .unwrap_or(0u64);
    let next = count + 1;
    env.storage()
        .persistent()
        .set(&DataKey::SplitCount, &next);
    next
}

// ── Validation ────────────────────────────────────────────────────────────────

fn validate_recipients(env: &Env, recipients: &Vec<Recipient>) -> Result<(), Error> {
    if recipients.is_empty() {
        return Err(Error::NoRecipients);
    }
    if recipients.len() > MAX_RECIPIENTS {
        return Err(Error::TooManyRecipients);
    }

    let mut total_bps: u32 = 0;
    // Track seen addresses using a simple Map<Address, bool>
    let mut seen: Map<Address, bool> = Map::new(env);

    for r in recipients.iter() {
        if r.bps == 0 {
            return Err(Error::ZeroWeight);
        }
        if seen.contains_key(r.address.clone()) {
            return Err(Error::DuplicateRecipient);
        }
        seen.set(r.address.clone(), true);
        total_bps = total_bps.checked_add(r.bps).unwrap_or(u32::MAX);
    }

    if total_bps != BASIS_POINTS_TOTAL {
        return Err(Error::InvalidWeightSum);
    }

    Ok(())
}

// ── Public entry points ───────────────────────────────────────────────────────

/// Create a new split pool.
/// Returns the newly assigned split_id.
pub fn create_split(env: &Env, admin: Address, recipients: Vec<Recipient>) -> Result<u64, Error> {
    admin.require_auth();
    validate_recipients(env, &recipients)?;

    let split_id = next_split_id(env);
    let config = SplitConfig {
        admin: admin.clone(),
        recipients,
    };

    env.storage()
        .persistent()
        .set(&DataKey::SplitConfig(split_id), &config);
    env.storage().persistent().extend_ttl(
        &DataKey::SplitConfig(split_id),
        SPLIT_TTL_LEDGERS,
        SPLIT_TTL_LEDGERS,
    );

    let recipient_count = config.recipients.len();
    events::split_created(env, split_id, &admin, recipient_count);
    Ok(split_id)
}

/// Deposit `amount` of `token` into the split pool.
/// Anyone can deposit; the split config is immutable after creation.
pub fn deposit(
    env: &Env,
    split_id: u64,
    token: Address,
    amount: i128,
    depositor: Address,
) -> Result<(), Error> {
    if amount <= 0 {
        return Err(Error::ZeroDeposit);
    }
    // Ensure the split exists.
    load_config(env, split_id)?;

    depositor.require_auth();

    // Pull tokens from the depositor into the contract.
    token::Client::new(env, &token).transfer(&depositor, &env.current_contract_address(), &amount);

    // Update accounting.
    let mut accounting = load_accounting(env, split_id, &token);
    accounting.total_deposited += amount;
    save_accounting(env, split_id, &token, &accounting);

    events::split_deposited(env, split_id, &token, amount, &depositor);
    Ok(())
}

/// Claim the caller's accumulated share of `token` from split `split_id`.
pub fn claim(
    env: &Env,
    split_id: u64,
    token: Address,
    recipient: Address,
) -> Result<i128, Error> {
    recipient.require_auth();

    let config = load_config(env, split_id)?;
    let mut accounting = load_accounting(env, split_id, &token);

    // Find this recipient's bps.
    let bps = config
        .recipients
        .iter()
        .find(|r| r.address == recipient)
        .map(|r| r.bps)
        .ok_or(Error::Unauthorized)?;

    // Total entitled = total_deposited * bps / BASIS_POINTS_TOTAL
    // Use i128 arithmetic; multiplication is safe because bps ≤ 10_000
    // and total_deposited fits well within i128.
    let total_entitled = accounting
        .total_deposited
        .checked_mul(bps as i128)
        .unwrap_or(i128::MAX)
        / BASIS_POINTS_TOTAL as i128;

    let already_claimed = accounting.claimed.get(recipient.clone()).unwrap_or(0);
    let claimable = total_entitled - already_claimed;

    if claimable <= 0 {
        return Err(Error::NothingToClaim);
    }

    // Update claimed mapping before transferring (checks-effects-interactions).
    accounting
        .claimed
        .set(recipient.clone(), already_claimed + claimable);
    save_accounting(env, split_id, &token, &accounting);

    // Transfer tokens from the contract to the recipient.
    token::Client::new(env, &token).transfer(
        &env.current_contract_address(),
        &recipient,
        &claimable,
    );

    events::split_claimed(env, split_id, &token, &recipient, claimable);
    Ok(claimable)
}

/// Read the split configuration.
pub fn get_split(env: &Env, split_id: u64) -> Result<SplitConfig, Error> {
    load_config(env, split_id)
}

/// Return the amount currently claimable by `recipient` for `token` in `split_id`.
pub fn get_claimable(
    env: &Env,
    split_id: u64,
    token: Address,
    recipient: Address,
) -> Result<i128, Error> {
    let config = load_config(env, split_id)?;
    let accounting = load_accounting(env, split_id, &token);

    let bps = config
        .recipients
        .iter()
        .find(|r| r.address == recipient)
        .map(|r| r.bps)
        .ok_or(Error::Unauthorized)?;

    let total_entitled = accounting
        .total_deposited
        .checked_mul(bps as i128)
        .unwrap_or(i128::MAX)
        / BASIS_POINTS_TOTAL as i128;

    let already_claimed = accounting.claimed.get(recipient.clone()).unwrap_or(0);
    let claimable = total_entitled - already_claimed;
    Ok(claimable.max(0))
}
