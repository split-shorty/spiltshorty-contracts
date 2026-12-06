#![cfg(test)]

extern crate std;

use soroban_sdk::{
    testutils::Address as _,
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
