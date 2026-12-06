#![cfg(test)]

extern crate std;

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env, Vec,
};

use crate::{types::Recipient, SplitShortyContract, SplitShortyContractClient};

// ── Test harness helpers ──────────────────────────────────────────────────────

struct TestCtx {
    env: Env,
    contract_id: Address,
    token_id: Address,
}

impl TestCtx {
    fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(SplitShortyContract, ());
        let token_admin = Address::generate(&env);
        let token_id = env
            .register_stellar_asset_contract_v2(token_admin)
            .address();

        Self { env, contract_id, token_id }
    }

    fn client(&self) -> SplitShortyContractClient<'_> {
        SplitShortyContractClient::new(&self.env, &self.contract_id)
    }

    fn token_client(&self) -> TokenClient<'_> {
        TokenClient::new(&self.env, &self.token_id)
    }

    fn sac_admin_client(&self) -> StellarAssetClient<'_> {
        StellarAssetClient::new(&self.env, &self.token_id)
    }

    fn mint_to(&self, addr: &Address, amount: i128) {
        self.sac_admin_client().mint(addr, &amount);
    }

    fn recipients_equal(&self, a: &Address, b: &Address, c: &Address) -> Vec<Recipient> {
        soroban_sdk::vec![
            &self.env,
            Recipient { address: a.clone(), bps: 3_334 },
            Recipient { address: b.clone(), bps: 3_333 },
            Recipient { address: c.clone(), bps: 3_333 },
        ]
    }
}

// ── create_split ──────────────────────────────────────────────────────────────

#[test]
fn test_create_split_valid_two_way() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 6_000 },
        Recipient { address: r2.clone(), bps: 4_000 },
    ];

    let split_id = client.create_split(&admin, &recipients);
    assert_eq!(split_id, 1);

    let config = client.get_split(&split_id);
    assert_eq!(config.admin, admin);
    assert_eq!(config.recipients.len(), 2);
}

#[test]
fn test_create_split_ids_increment() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 5_000 },
        Recipient { address: r2.clone(), bps: 5_000 },
    ];

    let id1 = client.create_split(&admin, &recipients);
    let id2 = client.create_split(&admin, &recipients);
    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
}

#[test]
#[should_panic]
fn test_create_split_rejects_empty_recipients() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let empty: Vec<Recipient> = soroban_sdk::vec![&ctx.env];

    client.create_split(&admin, &empty);
}

#[test]
#[should_panic]
fn test_create_split_rejects_wrong_weight_sum() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);

    // 4000 + 4000 = 8000 ≠ 10 000
    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 4_000 },
        Recipient { address: r2.clone(), bps: 4_000 },
    ];

    client.create_split(&admin, &recipients);
}

#[test]
#[should_panic]
fn test_create_split_rejects_zero_weight() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 10_000 },
        Recipient { address: r2.clone(), bps: 0 },
    ];

    client.create_split(&admin, &recipients);
}

#[test]
#[should_panic]
fn test_create_split_rejects_duplicate_recipient() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 5_000 },
        Recipient { address: r1.clone(), bps: 5_000 },
    ];

    client.create_split(&admin, &recipients);
}

// ── deposit ───────────────────────────────────────────────────────────────────

#[test]
fn test_deposit_increases_claimable() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 1_000_000);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 6_000 },
        Recipient { address: r2.clone(), bps: 4_000 },
    ];
    let split_id = client.create_split(&admin, &recipients);

    client.deposit(&split_id, &ctx.token_id, &1_000_000i128, &depositor);

    // r1 gets 60%, r2 gets 40%
    let r1_claimable = client.get_claimable(&split_id, &ctx.token_id, &r1);
    let r2_claimable = client.get_claimable(&split_id, &ctx.token_id, &r2);
    assert_eq!(r1_claimable, 600_000);
    assert_eq!(r2_claimable, 400_000);
}

#[test]
#[should_panic]
fn test_deposit_zero_amount_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 10_000 },
    ];
    let split_id = client.create_split(&admin, &recipients);

    client.deposit(&split_id, &ctx.token_id, &0i128, &depositor);
}

#[test]
#[should_panic]
fn test_deposit_to_nonexistent_split_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 1_000);

    client.deposit(&999u64, &ctx.token_id, &1_000i128, &depositor);
}

// ── claim ─────────────────────────────────────────────────────────────────────

#[test]
fn test_claim_transfers_correct_amounts() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 1_000_000);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 7_000 },
        Recipient { address: r2.clone(), bps: 3_000 },
    ];
    let split_id = client.create_split(&admin, &recipients);
    client.deposit(&split_id, &ctx.token_id, &1_000_000i128, &depositor);

    let claimed_r1 = client.claim(&split_id, &ctx.token_id, &r1);
    assert_eq!(claimed_r1, 700_000);
    assert_eq!(ctx.token_client().balance(&r1), 700_000);

    let claimed_r2 = client.claim(&split_id, &ctx.token_id, &r2);
    assert_eq!(claimed_r2, 300_000);
    assert_eq!(ctx.token_client().balance(&r2), 300_000);
}

#[test]
#[should_panic]
fn test_claim_nothing_to_claim_after_full_withdrawal() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 100_000);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 10_000 },
    ];
    let split_id = client.create_split(&admin, &recipients);
    client.deposit(&split_id, &ctx.token_id, &100_000i128, &depositor);

    client.claim(&split_id, &ctx.token_id, &r1);

    // Second claim should panic (NothingToClaim).
    client.claim(&split_id, &ctx.token_id, &r1);
}

#[test]
fn test_claim_accumulates_across_multiple_deposits() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 2_000_000);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 5_000 },
        Recipient { address: r2.clone(), bps: 5_000 },
    ];
    let split_id = client.create_split(&admin, &recipients);

    // First deposit, r1 claims immediately.
    client.deposit(&split_id, &ctx.token_id, &1_000_000i128, &depositor);
    let first = client.claim(&split_id, &ctx.token_id, &r1);
    assert_eq!(first, 500_000);

    // Second deposit arrives; r1 can claim only the new share.
    client.deposit(&split_id, &ctx.token_id, &1_000_000i128, &depositor);
    let second = client.claim(&split_id, &ctx.token_id, &r1);
    assert_eq!(second, 500_000);

    // r2 hasn't claimed yet — should get both deposit shares.
    let r2_total = client.claim(&split_id, &ctx.token_id, &r2);
    assert_eq!(r2_total, 1_000_000);
}

#[test]
#[should_panic]
fn test_claim_by_non_recipient_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let outsider = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 100_000);

    let recipients = soroban_sdk::vec![
        &ctx.env,
        Recipient { address: r1.clone(), bps: 10_000 },
    ];
    let split_id = client.create_split(&admin, &recipients);
    client.deposit(&split_id, &ctx.token_id, &100_000i128, &depositor);

    client.claim(&split_id, &ctx.token_id, &outsider);
}

// ── Rounding remainder test ───────────────────────────────────────────────────

#[test]
fn test_rounding_three_equal_recipients() {
    // 3 recipients at 3334 / 3333 / 3333 bps.
    // With 100 tokens deposited, integer entitlements:
    //   r1: 100 * 3334 / 10000 = 33
    //   r2: 100 * 3333 / 10000 = 33
    //   r3: 100 * 3333 / 10000 = 33
    // Total claimable = 99 (1 stroop of rounding dust stays in contract).
    let ctx = TestCtx::new();
    let client = ctx.client();

    let admin = Address::generate(&ctx.env);
    let r1 = Address::generate(&ctx.env);
    let r2 = Address::generate(&ctx.env);
    let r3 = Address::generate(&ctx.env);
    let depositor = Address::generate(&ctx.env);
    ctx.mint_to(&depositor, 100);

    let recipients = ctx.recipients_equal(&r1, &r2, &r3);
    let split_id = client.create_split(&admin, &recipients);
    client.deposit(&split_id, &ctx.token_id, &100i128, &depositor);

    let c1 = client.get_claimable(&split_id, &ctx.token_id, &r1);
    let c2 = client.get_claimable(&split_id, &ctx.token_id, &r2);
    let c3 = client.get_claimable(&split_id, &ctx.token_id, &r3);

    // Total entitlement is 99 due to integer rounding.
    assert_eq!(c1 + c2 + c3, 99);
    assert!(c1 >= 33 && c1 <= 34);

    // All three can claim.
    client.claim(&split_id, &ctx.token_id, &r1);
    client.claim(&split_id, &ctx.token_id, &r2);
    client.claim(&split_id, &ctx.token_id, &r3);
}

// ═══════════════════════════════════════════════════════════════════════════════
// Stream tests
// ═══════════════════════════════════════════════════════════════════════════════

// ── create_stream ─────────────────────────────────────────────────────────────

#[test]
fn test_create_stream_valid() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let start = 1_000u64;
    let cliff = 1_200u64;   // 200 s after start
    let end   = 2_000u64;   // 1 000 s total

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &start, &cliff, &end,
    );
    assert_eq!(stream_id, 1);

    let s = client.get_stream(&stream_id);
    assert_eq!(s.sender,       sender);
    assert_eq!(s.recipient,    recipient);
    assert_eq!(s.total_amount, 1_000_000);
    assert_eq!(s.claimed_amount, 0);
    assert!(!s.is_ended);
}

#[test]
fn test_stream_ids_increment() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let r = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 2_000_000);

    let id1 = client.create_stream(&sender, &r, &ctx.token_id, &1_000_000i128, &100u64, &100u64, &200u64);
    let id2 = client.create_stream(&sender, &r, &ctx.token_id, &1_000_000i128, &100u64, &100u64, &200u64);
    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
}

#[test]
#[should_panic]
fn test_create_stream_zero_amount_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();
    let sender = Address::generate(&ctx.env);
    let r = Address::generate(&ctx.env);
    client.create_stream(&sender, &r, &ctx.token_id, &0i128, &100u64, &100u64, &200u64);
}

#[test]
#[should_panic]
fn test_create_stream_cliff_before_start_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();
    let sender = Address::generate(&ctx.env);
    let r = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000);
    // cliff (50) < start (100) → InvalidCliff
    client.create_stream(&sender, &r, &ctx.token_id, &1_000i128, &100u64, &50u64, &200u64);
}

#[test]
#[should_panic]
fn test_create_stream_end_not_after_start_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();
    let sender = Address::generate(&ctx.env);
    let r = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000);
    // end (100) == start (100) → InvalidEndTime
    client.create_stream(&sender, &r, &ctx.token_id, &1_000i128, &100u64, &100u64, &100u64);
}

// ── vested_balance — pre-cliff ────────────────────────────────────────────────

#[test]
fn test_vested_balance_zero_before_cliff() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let r = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    // ledger timestamp = 0 by default in tests
    let stream_id = client.create_stream(
        &sender, &r, &ctx.token_id,
        &1_000_000i128,
        &1_000u64,  // start
        &2_000u64,  // cliff
        &3_000u64,  // end
    );

    // Now = 0, which is before start (1000) → vested = 0
    let bal = client.vested_balance(&stream_id);
    assert_eq!(bal, 0);
}

// ── vested_balance — mid-stream ────────────────────────────────────────────────

#[test]
fn test_vested_balance_mid_stream() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let r = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    // start=0, cliff=0, end=1000 so at t=500 exactly half should be vested
    let stream_id = client.create_stream(
        &sender, &r, &ctx.token_id,
        &1_000_000i128,
        &0u64,    // start
        &0u64,    // cliff (immediate)
        &1_000u64, // end
    );

    // Advance ledger to t=500
    ctx.env.ledger().with_mut(|l| l.timestamp = 500);

    let bal = client.vested_balance(&stream_id);
    assert_eq!(bal, 500_000);
}

// ── claim_stream — post-end full claim ────────────────────────────────────────

#[test]
fn test_claim_stream_full_after_end() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );

    // Advance past end
    ctx.env.ledger().with_mut(|l| l.timestamp = 2_000);

    let claimed = client.claim_stream(&stream_id, &recipient);
    assert_eq!(claimed, 1_000_000);
    assert_eq!(ctx.token_client().balance(&recipient), 1_000_000);

    // Stream should now be marked ended
    let s = client.get_stream(&stream_id);
    assert!(s.is_ended);
}

// ── claim_stream — partial mid-stream claim ────────────────────────────────────

#[test]
fn test_claim_stream_partial_then_rest() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );

    // Claim at t=400 → 400 000 tokens
    ctx.env.ledger().with_mut(|l| l.timestamp = 400);
    let first = client.claim_stream(&stream_id, &recipient);
    assert_eq!(first, 400_000);

    // Claim at t=700 → another 300 000 tokens
    ctx.env.ledger().with_mut(|l| l.timestamp = 700);
    let second = client.claim_stream(&stream_id, &recipient);
    assert_eq!(second, 300_000);

    assert_eq!(ctx.token_client().balance(&recipient), 700_000);
}

// ── claim_stream — non-recipient rejected ─────────────────────────────────────

#[test]
#[should_panic]
fn test_claim_stream_wrong_recipient_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    let outsider = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );
    ctx.env.ledger().with_mut(|l| l.timestamp = 500);
    client.claim_stream(&stream_id, &outsider);
}

// ── claim_stream — nothing before cliff ───────────────────────────────────────

#[test]
#[should_panic]
fn test_claim_stream_nothing_before_cliff() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    // cliff at t=500, ledger stays at t=0
    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &500u64, &1_000u64,
    );
    client.claim_stream(&stream_id, &recipient);
}

// ── cancel_stream — mid-stream ────────────────────────────────────────────────

#[test]
fn test_cancel_stream_mid_stream() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );

    // Cancel at t=300: recipient gets 300 000, sender gets 700 000 back
    ctx.env.ledger().with_mut(|l| l.timestamp = 300);
    client.cancel_stream(&stream_id, &sender);

    assert_eq!(ctx.token_client().balance(&recipient), 300_000);
    assert_eq!(ctx.token_client().balance(&sender), 700_000);

    let s = client.get_stream(&stream_id);
    assert!(s.is_ended);
}

// ── cancel_stream — after partial recipient claim ─────────────────────────────

#[test]
fn test_cancel_stream_after_partial_claim() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );

    // Recipient claims 200 000 at t=200
    ctx.env.ledger().with_mut(|l| l.timestamp = 200);
    client.claim_stream(&stream_id, &recipient);
    assert_eq!(ctx.token_client().balance(&recipient), 200_000);

    // Cancel at t=500: vested=500 000, already_claimed=200 000
    // → recipient gets 300 000 more, sender gets 500 000 back
    ctx.env.ledger().with_mut(|l| l.timestamp = 500);
    client.cancel_stream(&stream_id, &sender);

    assert_eq!(ctx.token_client().balance(&recipient), 500_000);
    assert_eq!(ctx.token_client().balance(&sender), 500_000);
}

// ── cancel_stream — wrong sender rejected ─────────────────────────────────────

#[test]
#[should_panic]
fn test_cancel_stream_wrong_sender_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    let outsider = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );
    ctx.env.ledger().with_mut(|l| l.timestamp = 300);
    client.cancel_stream(&stream_id, &outsider);
}

// ── cancel_stream — already ended rejected ────────────────────────────────────

#[test]
#[should_panic]
fn test_cancel_already_ended_stream_rejected() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 1_000_000);

    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &1_000_000i128, &0u64, &0u64, &1_000u64,
    );

    ctx.env.ledger().with_mut(|l| l.timestamp = 300);
    client.cancel_stream(&stream_id, &sender);

    // Second cancel should panic
    client.cancel_stream(&stream_id, &sender);
}

// ── Full lifecycle: pre-cliff → mid → post-end ────────────────────────────────

#[test]
fn test_stream_full_lifecycle() {
    let ctx = TestCtx::new();
    let client = ctx.client();

    let sender = Address::generate(&ctx.env);
    let recipient = Address::generate(&ctx.env);
    ctx.mint_to(&sender, 10_000);

    // start=0, cliff=200, end=1000 (800 s of active vesting)
    let stream_id = client.create_stream(
        &sender, &recipient, &ctx.token_id,
        &10_000i128, &0u64, &200u64, &1_000u64,
    );

    // t=100 — before cliff, nothing claimable
    ctx.env.ledger().with_mut(|l| l.timestamp = 100);
    assert_eq!(client.vested_balance(&stream_id), 0);

    // t=600 — mid-stream: vested = 10_000 * 600/1000 = 6_000
    ctx.env.ledger().with_mut(|l| l.timestamp = 600);
    assert_eq!(client.vested_balance(&stream_id), 6_000);

    let mid = client.claim_stream(&stream_id, &recipient);
    assert_eq!(mid, 6_000);

    // t=1500 — after end: vested = 10_000, already claimed 6_000 → 4_000 left
    ctx.env.ledger().with_mut(|l| l.timestamp = 1_500);
    assert_eq!(client.vested_balance(&stream_id), 4_000);

    let final_claim = client.claim_stream(&stream_id, &recipient);
    assert_eq!(final_claim, 4_000);
    assert_eq!(ctx.token_client().balance(&recipient), 10_000);

    let s = client.get_stream(&stream_id);
    assert!(s.is_ended);
}
