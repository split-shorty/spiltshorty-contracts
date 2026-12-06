use soroban_sdk::{token, Address, Env};

use crate::errors::Error;
use crate::events;
use crate::types::{DataKey, StreamConfig};

// ── Constants ─────────────────────────────────────────────────────────────────

/// Persistent storage TTL extension in ledgers (~30 days at 5 s/ledger).
pub const STREAM_TTL_LEDGERS: u32 = 518_400;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn load_stream(env: &Env, stream_id: u64) -> Result<StreamConfig, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::StreamConfig(stream_id))
        .ok_or(Error::NotFound)
}

fn save_stream(env: &Env, stream_id: u64, stream: &StreamConfig) {
    env.storage()
        .persistent()
        .set(&DataKey::StreamConfig(stream_id), stream);
    env.storage().persistent().extend_ttl(
        &DataKey::StreamConfig(stream_id),
        STREAM_TTL_LEDGERS,
        STREAM_TTL_LEDGERS,
    );
}

fn next_stream_id(env: &Env) -> u64 {
    let count: u64 = env
        .storage()
        .persistent()
        .get(&DataKey::StreamCount)
        .unwrap_or(0u64);
    let next = count + 1;
    env.storage()
        .persistent()
        .set(&DataKey::StreamCount, &next);
    next
}

/// Compute how many tokens have vested up to `now`.
///
/// Rules:
/// - Before cliff_time: 0
/// - After end_time:    total_amount
/// - In between:        total_amount * (now - start_time) / (end_time - start_time)
fn compute_vested(stream: &StreamConfig, now: u64) -> i128 {
    if now < stream.cliff_time {
        return 0;
    }
    if now >= stream.end_time {
        return stream.total_amount;
    }
    let elapsed = (now - stream.start_time) as i128;
    let duration = (stream.end_time - stream.start_time) as i128;
    // Safe: total_amount ≤ i128::MAX, elapsed ≤ duration, so product fits.
    stream.total_amount * elapsed / duration
}

// ── Public entry points ───────────────────────────────────────────────────────

/// Lock `total_amount` of `token` from `sender` into a new stream.
///
/// Returns the newly assigned `stream_id`.
pub fn create_stream(
    env: &Env,
    sender: Address,
    recipient: Address,
    token: Address,
    total_amount: i128,
    start_time: u64,
    cliff_time: u64,
    end_time: u64,
) -> Result<u64, Error> {
    sender.require_auth();

    if total_amount <= 0 {
        return Err(Error::ZeroAmount);
    }
    if cliff_time < start_time {
        return Err(Error::InvalidCliff);
    }
    if end_time <= start_time {
        return Err(Error::InvalidEndTime);
    }

    // Pull tokens from sender into the contract.
    token::Client::new(env, &token).transfer(
        &sender,
        &env.current_contract_address(),
        &total_amount,
    );

    let stream_id = next_stream_id(env);
    let stream = StreamConfig {
        sender: sender.clone(),
        recipient: recipient.clone(),
        token: token.clone(),
        total_amount,
        start_time,
        cliff_time,
        end_time,
        claimed_amount: 0,
        is_ended: false,
    };
    save_stream(env, stream_id, &stream);

    events::stream_created(env, stream_id, &sender, &recipient, &token, total_amount);
    Ok(stream_id)
}

/// Return the amount vested so far minus what has already been claimed.
pub fn vested_balance(env: &Env, stream_id: u64) -> Result<i128, Error> {
    let stream = load_stream(env, stream_id)?;
    if stream.is_ended {
        return Ok(0);
    }
    let now = env.ledger().timestamp();
    let vested = compute_vested(&stream, now);
    Ok((vested - stream.claimed_amount).max(0))
}

/// Claim all currently claimable tokens from stream `stream_id`.
///
/// Only the stream recipient may call this.
pub fn claim_stream(env: &Env, stream_id: u64, recipient: Address) -> Result<i128, Error> {
    recipient.require_auth();

    let mut stream = load_stream(env, stream_id)?;

    if stream.is_ended {
        return Err(Error::StreamEnded);
    }
    if stream.recipient != recipient {
        return Err(Error::Unauthorized);
    }

    let now = env.ledger().timestamp();
    let vested = compute_vested(&stream, now);
    let claimable = (vested - stream.claimed_amount).max(0);

    if claimable <= 0 {
        return Err(Error::NothingToClaim);
    }

    // Check-effects-interactions: update state before transferring.
    stream.claimed_amount += claimable;
    // If fully vested and fully claimed, mark ended.
    if stream.claimed_amount >= stream.total_amount {
        stream.is_ended = true;
    }
    save_stream(env, stream_id, &stream);

    token::Client::new(env, &stream.token).transfer(
        &env.current_contract_address(),
        &recipient,
        &claimable,
    );

    events::stream_claimed(env, stream_id, &recipient, claimable);
    Ok(claimable)
}

/// Cancel the stream.
///
/// Only the stream sender may cancel.
/// Vested tokens are sent to the recipient; unvested tokens are refunded to the sender.
pub fn cancel_stream(env: &Env, stream_id: u64, sender: Address) -> Result<(), Error> {
    sender.require_auth();

    let mut stream = load_stream(env, stream_id)?;

    if stream.is_ended {
        return Err(Error::StreamEnded);
    }
    if stream.sender != sender {
        return Err(Error::Unauthorized);
    }

    let now = env.ledger().timestamp();
    let vested = compute_vested(&stream, now);
    let to_recipient = (vested - stream.claimed_amount).max(0);
    let to_sender = stream.total_amount - vested;

    // Mark ended before any transfers (re-entrancy guard).
    stream.is_ended = true;
    stream.claimed_amount = vested;
    save_stream(env, stream_id, &stream);

    let token_client = token::Client::new(env, &stream.token);

    if to_recipient > 0 {
        token_client.transfer(
            &env.current_contract_address(),
            &stream.recipient,
            &to_recipient,
        );
    }
    if to_sender > 0 {
        token_client.transfer(
            &env.current_contract_address(),
            &sender,
            &to_sender,
        );
    }

    events::stream_cancelled(env, stream_id, to_recipient, to_sender);
    Ok(())
}

/// Read the stream configuration.
pub fn get_stream(env: &Env, stream_id: u64) -> Result<StreamConfig, Error> {
    load_stream(env, stream_id)
}
