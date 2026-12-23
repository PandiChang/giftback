#![cfg(test)]

use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::token::{Client as TokenClient, StellarAssetClient};
use soroban_sdk::Env;

const NOW: u64 = 1_700_000_000;
const DAY: u64 = 24 * 60 * 60;

struct Fixture {
    env: Env,
    contract_id: Address,
    client: GiftBackClient<'static>,
    token: Address,
    sender: Address,
    recipient: Address,
    merchant: Address,
    stranger: Address,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);
    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token = sac.address();
    let mint = StellarAssetClient::new(&env, &token);
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let merchant = Address::generate(&env);
    let stranger = Address::generate(&env);
    mint.mint(&sender, &1_000_000);
    mint.mint(&merchant, &1_000_000);
    let contract_id = env.register(GiftBack, ());
    let client = GiftBackClient::new(&env, &contract_id);
    Fixture {
        env,
        contract_id,
        client,
        token,
        sender,
        recipient,
        merchant,
        stranger,
    }
}

impl Fixture {
    fn balance(&self, who: &Address) -> i128 {
        TokenClient::new(&self.env, &self.token).balance(who)
    }
    fn contract_balance(&self) -> i128 {
        self.balance(&self.contract_id)
    }
    fn create(&self, amount: i128, expires_at: u64) -> u64 {
        self.client.create_card(
            &self.sender,
            &self.recipient,
            &self.merchant,
            &self.token,
            &amount,
            &expires_at,
        )
    }
}

#[test]
fn create_redeem_with_bonus_sweeps_rounding_remainder() {
    let f = setup();
    let id = f.create(100, NOW + 30 * DAY);
    assert_eq!(id, 1);
    assert_eq!(f.client.card_count(), 1);
    f.client.add_bonus(&f.merchant, &id, &10);

    // 33/33/34 of principal against a 10 bonus releases 3/3/4.
    assert_eq!(f.client.redeem(&f.recipient, &id, &33), 36);
    assert_eq!(f.client.redeem(&f.recipient, &id, &33), 36);
    assert_eq!(f.client.redeem(&f.recipient, &id, &34), 38);

    let card = f.client.get_card(&id);
    assert_eq!(card.status, CardStatus::Exhausted);
    assert_eq!(card.principal_left, 0);
    assert_eq!(card.bonus_left, 0);
    assert_eq!(card.bonus_released, 10);
    assert_eq!(f.contract_balance(), 0);
    // Merchant: 1_000_000 - 10 bonus + 110 redeemed.
    assert_eq!(f.balance(&f.merchant), 1_000_100);
    assert_eq!(f.balance(&f.sender), 999_900);
}

#[test]
fn expiry_gives_back_unspent_principal_and_unreleased_bonus() {
    let f = setup();
    let id = f.create(100, NOW + 7 * DAY);
    f.client.add_bonus(&f.merchant, &id, &10);
    f.client.redeem(&f.recipient, &id, &40); // releases 4 of bonus

    // Too early: refund is rejected, card untouched.
    assert!(matches!(
        f.client.try_expire_refund(&id),
        Err(Ok(Error::NotYetExpired))
    ));

    f.env.ledger().set_timestamp(NOW + 7 * DAY);
    // Redeem at the exact expiry second is already too late.
    assert!(matches!(
        f.client.try_redeem(&f.recipient, &id, &1),
        Err(Ok(Error::CardExpired))
    ));
    // Anyone may trigger the give-back; money only returns to its owners.
    f.client.expire_refund(&id);
    let card = f.client.get_card(&id);
    assert_eq!(card.status, CardStatus::ExpiredRefunded);
    assert_eq!(f.balance(&f.sender), 999_960); // 60 of 100 back
    assert_eq!(f.balance(&f.merchant), 1_000_000 - 10 + 44 + 6);
    assert_eq!(f.contract_balance(), 0);

    // No double settlement.
    assert!(matches!(
        f.client.try_expire_refund(&id),
        Err(Ok(Error::CardNotActive))
    ));
    assert!(matches!(
        f.client.try_redeem(&f.recipient, &id, &1),
        Err(Ok(Error::CardNotActive))
    ));
}

#[test]
fn redeem_one_second_before_expiry_still_works() {
    let f = setup();
    let id = f.create(50, NOW + DAY);
    f.env.ledger().set_timestamp(NOW + DAY - 1);
    assert_eq!(f.client.redeem(&f.recipient, &id, &50), 50);
    assert_eq!(f.client.get_card(&id).status, CardStatus::Exhausted);
}

#[test]
fn regift_moves_spending_right_and_blocks_old_recipient() {
    let f = setup();
    let id = f.create(80, NOW + 30 * DAY);
    let friend = Address::generate(&f.env);
    f.client.regift(&f.recipient, &id, &friend);
    assert_eq!(f.client.get_card(&id).regift_count, 1);
    assert!(matches!(
        f.client.try_redeem(&f.recipient, &id, &1),
        Err(Ok(Error::InvalidParty))
    ));
    assert_eq!(f.client.redeem(&friend, &id, &80), 80);
    // Regifting to the merchant (self-redeem) is rejected on a fresh card.
    let id2 = f.create(10, NOW + 30 * DAY);
    assert!(matches!(
        f.client.try_regift(&f.recipient, &id2, &f.merchant.clone()),
        Err(Ok(Error::InvalidParty))
    ));
}

#[test]
fn joint_cancel_refunds_both_sides_after_partial_redeem() {
    let f = setup();
    let id = f.create(100, NOW + 30 * DAY);
    f.client.add_bonus(&f.merchant, &id, &20);
    f.client.redeem(&f.recipient, &id, &25); // releases 5 bonus
    f.client.cancel(&id);
    let card = f.client.get_card(&id);
    assert_eq!(card.status, CardStatus::Cancelled);
    assert_eq!(f.balance(&f.sender), 999_975); // 75 unspent principal back
    assert_eq!(f.balance(&f.merchant), 1_000_000 - 20 + 30 + 15);
    assert_eq!(f.contract_balance(), 0);
}

#[test]
fn top_up_pauses_but_never_reverses_bonus_release() {
    let f = setup();
    let id = f.create(100, NOW + 30 * DAY);
    f.client.add_bonus(&f.merchant, &id, &10);
    assert_eq!(f.client.redeem(&f.recipient, &id, &50), 55); // +5 bonus
    f.client.top_up(&f.sender, &id, &100); // pool now 200, redeemed 50
    // Next 50: target = 10*100/200 = 5, already released -> bonus 0.
    assert_eq!(f.client.redeem(&f.recipient, &id, &50), 50);
    // Final 100 exhausts the card and sweeps the remaining 5 bonus.
    assert_eq!(f.client.redeem(&f.recipient, &id, &100), 105);
    assert_eq!(f.contract_balance(), 0);
    assert_eq!(f.balance(&f.merchant), 1_000_000 - 10 + 210);
}

#[test]
fn invalid_inputs_are_rejected_without_moving_money() {
    let f = setup();
    // Zero / negative amount.
    assert!(matches!(
        f.client.try_create_card(
            &f.sender, &f.recipient, &f.merchant, &f.token, &0, &(NOW + DAY)
        ),
        Err(Ok(Error::InvalidAmount))
    ));
    // Expiry in the past and beyond the two-year cap.
    assert!(matches!(
        f.client.try_create_card(
            &f.sender, &f.recipient, &f.merchant, &f.token, &10, &NOW
        ),
        Err(Ok(Error::InvalidExpiry))
    ));
    assert!(matches!(
        f.client.try_create_card(
            &f.sender,
            &f.recipient,
            &f.merchant,
            &f.token,
            &10,
            &(NOW + MAX_DURATION_SECS + 1)
        ),
        Err(Ok(Error::ExpiryTooFar))
    ));
    // Recipient == merchant.
    assert!(matches!(
        f.client.try_create_card(
            &f.sender, &f.merchant, &f.merchant, &f.token, &10, &(NOW + DAY)
        ),
        Err(Ok(Error::InvalidParty))
    ));
    assert_eq!(f.client.card_count(), 0);
    assert_eq!(f.contract_balance(), 0);
    // The contract itself as any party (or token) would lock funds forever.
    for (s, r, m, t) in [
        (&f.contract_id, &f.recipient, &f.merchant, &f.token),
        (&f.sender, &f.contract_id, &f.merchant, &f.token),
        (&f.sender, &f.recipient, &f.contract_id, &f.token),
        (&f.sender, &f.recipient, &f.merchant, &f.contract_id),
    ] {
        assert!(matches!(
            f.client.try_create_card(s, r, m, t, &10, &(NOW + DAY)),
            Err(Ok(Error::InvalidParty))
        ));
    }
    assert_eq!(f.client.card_count(), 0);
    assert_eq!(f.contract_balance(), 0);

    let id = f.create(60, NOW + 30 * DAY);
    // Regifting to the contract is likewise rejected.
    assert!(matches!(
        f.client.try_regift(&f.recipient, &id, &f.contract_id.clone()),
        Err(Ok(Error::InvalidParty))
    ));
    // Over-redeem, wrong redeemer, bonus from a non-merchant, top-up by a
    // non-sender, unknown card.
    assert!(matches!(
        f.client.try_redeem(&f.recipient, &id, &61),
        Err(Ok(Error::InsufficientBalance))
    ));
    assert!(matches!(
        f.client.try_redeem(&f.stranger, &id, &1),
        Err(Ok(Error::InvalidParty))
    ));
    assert!(matches!(
        f.client.try_add_bonus(&f.stranger, &id, &5),
        Err(Ok(Error::InvalidParty))
    ));
    assert!(matches!(
        f.client.try_top_up(&f.stranger, &id, &5),
        Err(Ok(Error::InvalidParty))
    ));
    assert!(matches!(
        f.client.try_get_card(&999),
        Err(Ok(Error::NotFound))
    ));
    assert_eq!(f.contract_balance(), 60);
}

#[test]
fn conservation_across_many_cards() {
    let f = setup();
    let mut expected_locked: i128 = 0;
    for i in 0..12i128 {
        let amount = 37 + i * 11;
        let id = f.create(amount, NOW + (10 + i as u64) * DAY);
        if i > 0 { f.client.add_bonus(&f.merchant, &id, &(i * 3)); } // 0 bonus is InvalidAmount
        expected_locked += amount + i * 3;
        let spend = amount / 3;
        let paid = f.client.redeem(&f.recipient, &id, &spend);
        expected_locked -= paid;
        assert_eq!(f.contract_balance(), expected_locked);
        let card = f.client.get_card(&id);
        assert_eq!(card.principal_left + card.bonus_left, {
            let others: i128 = (1..id)
                .map(|prev| {
                    let c = f.client.get_card(&prev);
                    c.principal_left + c.bonus_left
                })
                .sum();
            expected_locked - others
        });
    }
}

#[test]
fn actions_require_real_authorization() {
    // No mock_all_auths: an unsigned create must fail at require_auth.
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let admin = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(admin).address();
    let contract_id = env.register(GiftBack, ());
    let client = GiftBackClient::new(&env, &contract_id);
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let merchant = Address::generate(&env);
    assert!(client
        .try_create_card(&sender, &recipient, &merchant, &token, &10, &(NOW + DAY))
        .is_err());
    assert_eq!(client.card_count(), 0);
}

#[test]
fn mul_div_floor_matches_naive_for_small_values_and_handles_large() {
    for a in [0i128, 1, 7, 100, 999] {
        for b in [0i128, 1, 33, 100] {
            for den in [1i128, 3, 100, 777] {
                assert_eq!(mul_div_floor(a, b, den).unwrap(), a * b / den);
            }
        }
    }
    // Values whose naive product would overflow i128 still compute exactly:
    // floor(MAX/2 * 2 / 2) = floor(MAX/2).
    let big = i128::MAX / 2;
    assert_eq!(mul_div_floor(big, 2, 2).unwrap(), big);
    assert!(matches!(mul_div_floor(1, 1, 0), Err(Error::InvalidAmount)));
}
