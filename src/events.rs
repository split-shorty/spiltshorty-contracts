use soroban_sdk::{Address, Env, Symbol, symbol_short, Vec};

// ── Split events ──────────────────────────────────────────────────────────────

pub fn split_created(env: &Env, split_id: u64, admin: &Address, recipient_count: u32) {
    let topics = (
        symbol_short!("SPLIT_CRT"),
        split_id,
        admin.clone(),
    );
    env.events().publish(topics, recipient_count);
}

pub fn split_deposited(env: &Env, split_id: u64, token: &Address, amount: i128, depositor: &Address) {
    let topics = (
        symbol_short!("SPLIT_DEP"),
        split_id,
        token.clone(),
    );
    // publish (amount, depositor) as a tuple value
    env.events().publish(topics, (amount, depositor.clone()));
}

pub fn split_claimed(env: &Env, split_id: u64, token: &Address, recipient: &Address, amount: i128) {
    let topics = (
        symbol_short!("SPLIT_CLM"),
        split_id,
        token.clone(),
    );
    env.events().publish(topics, (recipient.clone(), amount));
}

// ── Stream events ─────────────────────────────────────────────────────────────

pub fn stream_created(
    env: &Env,
    stream_id: u64,
    sender: &Address,
    recipient: &Address,
    token: &Address,
    total_amount: i128,
) {
    let topics = (
        symbol_short!("STR_CRT"),
        stream_id,
        sender.clone(),
    );
    env.events()
        .publish(topics, (recipient.clone(), token.clone(), total_amount));
}

pub fn stream_claimed(env: &Env, stream_id: u64, recipient: &Address, amount: i128) {
    let topics = (symbol_short!("STR_CLM"), stream_id, recipient.clone());
    env.events().publish(topics, amount);
}

pub fn stream_cancelled(
    env: &Env,
    stream_id: u64,
    vested_to_recipient: i128,
    refund_to_sender: i128,
) {
    let topics = (symbol_short!("STR_CAN"), stream_id);
    env.events()
        .publish(topics, (vested_to_recipient, refund_to_sender));
}
