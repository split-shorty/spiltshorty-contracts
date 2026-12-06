use soroban_sdk::{contractevent, Address, Env};

// ── Split events ──────────────────────────────────────────────────────────────

#[contractevent(topics = ["split", "created"])]
pub struct SplitCreated {
    pub split_id: u64,
    pub admin: Address,
    pub recipient_count: u32,
}

#[contractevent(topics = ["split", "deposited"])]
pub struct SplitDeposited {
    pub split_id: u64,
    pub token: Address,
    pub depositor: Address,
    pub amount: i128,
}

#[contractevent(topics = ["split", "claimed"])]
pub struct SplitClaimed {
    pub split_id: u64,
    pub token: Address,
    pub recipient: Address,
    pub amount: i128,
}

// ── Stream events ─────────────────────────────────────────────────────────────

#[contractevent(topics = ["stream", "created"])]
pub struct StreamCreated {
    pub stream_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub token: Address,
    pub total_amount: i128,
}

#[contractevent(topics = ["stream", "claimed"])]
pub struct StreamClaimed {
    pub stream_id: u64,
    pub recipient: Address,
    pub amount: i128,
}

#[contractevent(topics = ["stream", "cancelled"])]
pub struct StreamCancelled {
    pub stream_id: u64,
    pub vested_to_recipient: i128,
    pub refund_to_sender: i128,
}

// ── Emit helpers ──────────────────────────────────────────────────────────────

pub fn split_created(env: &Env, split_id: u64, admin: &Address, recipient_count: u32) {
    SplitCreated {
        split_id,
        admin: admin.clone(),
        recipient_count,
    }
    .publish(env);
}

pub fn split_deposited(env: &Env, split_id: u64, token: &Address, amount: i128, depositor: &Address) {
    SplitDeposited {
        split_id,
        token: token.clone(),
        depositor: depositor.clone(),
        amount,
    }
    .publish(env);
}

pub fn split_claimed(env: &Env, split_id: u64, token: &Address, recipient: &Address, amount: i128) {
    SplitClaimed {
        split_id,
        token: token.clone(),
        recipient: recipient.clone(),
        amount,
    }
    .publish(env);
}

pub fn stream_created(
    env: &Env,
    stream_id: u64,
    sender: &Address,
    recipient: &Address,
    token: &Address,
    total_amount: i128,
) {
    StreamCreated {
        stream_id,
        sender: sender.clone(),
        recipient: recipient.clone(),
        token: token.clone(),
        total_amount,
    }
    .publish(env);
}

pub fn stream_claimed(env: &Env, stream_id: u64, recipient: &Address, amount: i128) {
    StreamClaimed {
        stream_id,
        recipient: recipient.clone(),
        amount,
    }
    .publish(env);
}

pub fn stream_cancelled(
    env: &Env,
    stream_id: u64,
    vested_to_recipient: i128,
    refund_to_sender: i128,
) {
    StreamCancelled {
        stream_id,
        vested_to_recipient,
        refund_to_sender,
    }
    .publish(env);
}
