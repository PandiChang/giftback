#![no_std]
//! GiftBack — gift cards that give back what's left.
//!
//! A sender locks tokens (XLM via its Stellar Asset Contract, USDC, or any
//! SEP-41 token) into this contract as a gift card for one recipient at one
//! merchant. The recipient redeems in parts; the merchant may add a bonus
//! match that is released to the merchant in proportion to principal
//! redeemed. Whatever principal is unspent at expiry goes back to the
//! sender, and whatever bonus is unreleased goes back to the merchant —
//! there is no "breakage" profit for anyone.
//!
//! There is no admin, no pause switch and no protocol fee: nobody, including
//! the deployer, can move a card's funds outside the rules below.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
};

/// Longest allowed card lifetime: two years, in seconds.
pub const MAX_DURATION_SECS: u64 = 2 * 365 * 24 * 60 * 60;

// Storage rent: extend a card entry when its remaining TTL drops below
// ~2.3 days of ledgers, out to ~58 days. Anyone can also extend/restore
// entries permissionlessly; archiving never destroys the funds.
const TTL_THRESHOLD: u32 = 40_000;
const TTL_EXTEND_TO: u32 = 1_000_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotFound = 1,
    InvalidAmount = 2,
    InvalidExpiry = 3,
    ExpiryTooFar = 4,
    CardNotActive = 5,
    CardExpired = 6,
    NotYetExpired = 7,
    InsufficientBalance = 8,
    InvalidParty = 9,
    Overflow = 10,
    NothingReceived = 11,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CardStatus {
    Active = 0,
    Exhausted = 1,
    ExpiredRefunded = 2,
    Cancelled = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Card {
    pub sender: Address,
    pub recipient: Address,
    pub merchant: Address,
    pub token: Address,
    /// Total principal credited (actual received, after any token fees).
    pub principal_total: i128,
    pub principal_left: i128,
    /// Total merchant bonus credited (actual received).
    pub bonus_total: i128,
    pub bonus_left: i128,
    pub bonus_released: i128,
    pub redeemed_principal: i128,
    pub created_at: u64,
    pub expires_at: u64,
    pub regift_count: u32,
    pub status: CardStatus,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    NextId,
    Card(u64),
}

#[contractevent]
pub struct CardCreated {
    #[topic]
    pub card_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub merchant: Address,
    pub token: Address,
    pub amount: i128,
    pub expires_at: u64,
}

#[contractevent]
pub struct BonusAdded {
    #[topic]
    pub card_id: u64,
    pub amount: i128,
    pub bonus_total: i128,
}

#[contractevent]
pub struct ToppedUp {
    #[topic]
    pub card_id: u64,
    pub amount: i128,
    pub principal_total: i128,
}

#[contractevent]
pub struct Redeemed {
    #[topic]
    pub card_id: u64,
    pub principal: i128,
    pub bonus: i128,
    pub principal_left: i128,
}

#[contractevent]
pub struct Regifted {
    #[topic]
    pub card_id: u64,
    pub from: Address,
    pub to: Address,
}

#[contractevent]
pub struct CardClosed {
    #[topic]
    pub card_id: u64,
    pub status: CardStatus,
    pub refunded_to_sender: i128,
    pub refunded_to_merchant: i128,
}

#[contract]
pub struct GiftBack;

#[contractimpl]
impl GiftBack {
    /// Create a gift card. The sender signs and funds it in the same call.
    /// Returns the new card id (ids start at 1 and never repeat).
    pub fn create_card(
        env: Env,
        sender: Address,
        recipient: Address,
        merchant: Address,
        token: Address,
        amount: i128,
        expires_at: u64,
    ) -> Result<u64, Error> {
        sender.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        // A recipient who is also the merchant could redeem to themselves
        // and drain the bonus instantly; that is not a gift card.
        if recipient == merchant {
            return Err(Error::InvalidParty);
        }
        // The contract itself can never sign, redeem or receive a refund:
        // naming it as a party (or as the token) would lock funds in a
        // card nobody can settle. Reject before any money moves.
        let me = env.current_contract_address();
        if sender == me || recipient == me || merchant == me || token == me {
            return Err(Error::InvalidParty);
        }
        let now = env.ledger().timestamp();
        if expires_at <= now {
            return Err(Error::InvalidExpiry);
        }
        if expires_at - now > MAX_DURATION_SECS {
            return Err(Error::ExpiryTooFar);
        }

        let received = Self::pull(&env, &token, &sender, amount)?;
        let id = Self::next_id(&env);
        let card = Card {
            sender: sender.clone(),
            recipient: recipient.clone(),
            merchant: merchant.clone(),
            token: token.clone(),
            principal_total: received,
            principal_left: received,
            bonus_total: 0,
            bonus_left: 0,
            bonus_released: 0,
            redeemed_principal: 0,
            created_at: now,
            expires_at,
            regift_count: 0,
            status: CardStatus::Active,
        };
        Self::save(&env, id, &card);
        env.storage().persistent().set(&DataKey::NextId, &(id + 1));
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::NextId, TTL_THRESHOLD, TTL_EXTEND_TO);
        CardCreated {
            card_id: id,
            sender,
            recipient,
            merchant,
            token,
            amount: received,
            expires_at,
        }
        .publish(&env);
        Ok(id)
    }

    /// Merchant adds a bonus match to an active card. The bonus is released
    /// to the merchant in proportion to principal redeemed (see `redeem`),
    /// and any unreleased part returns to the merchant on expiry/cancel.
    pub fn add_bonus(env: Env, merchant: Address, card_id: u64, amount: i128) -> Result<(), Error> {
        merchant.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut card = Self::load(&env, card_id)?;
        if merchant != card.merchant {
            return Err(Error::InvalidParty);
        }
        Self::require_active_unexpired(&env, &card)?;
        let received = Self::pull(&env, &card.token.clone(), &merchant, amount)?;
        card.bonus_total = card.bonus_total.checked_add(received).ok_or(Error::Overflow)?;
        card.bonus_left = card.bonus_left.checked_add(received).ok_or(Error::Overflow)?;
        let bonus_total = card.bonus_total;
        Self::save(&env, card_id, &card);
        BonusAdded {
            card_id,
            amount: received,
            bonus_total,
        }
        .publish(&env);
        Ok(())
    }

    /// Sender tops up the principal of an active card. Topping up after a
    /// bonus was added only delays bonus release (the release target is
    /// monotonic and the full bonus is still released once the enlarged
    /// principal is fully redeemed); it never claws bonus back.
    pub fn top_up(env: Env, sender: Address, card_id: u64, amount: i128) -> Result<(), Error> {
        sender.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut card = Self::load(&env, card_id)?;
        if sender != card.sender {
            return Err(Error::InvalidParty);
        }
        Self::require_active_unexpired(&env, &card)?;
        let received = Self::pull(&env, &card.token.clone(), &sender, amount)?;
        card.principal_total = card
            .principal_total
            .checked_add(received)
            .ok_or(Error::Overflow)?;
        card.principal_left = card
            .principal_left
            .checked_add(received)
            .ok_or(Error::Overflow)?;
        let principal_total = card.principal_total;
        Self::save(&env, card_id, &card);
        ToppedUp {
            card_id,
            amount: received,
            principal_total,
        }
        .publish(&env);
        Ok(())
    }

    /// Recipient redeems `amount` of principal at the merchant. The contract
    /// pays the merchant the principal plus the bonus share earned by this
    /// redemption, and returns the total paid.
    pub fn redeem(env: Env, recipient: Address, card_id: u64, amount: i128) -> Result<i128, Error> {
        recipient.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut card = Self::load(&env, card_id)?;
        if recipient != card.recipient {
            return Err(Error::InvalidParty);
        }
        Self::require_active_unexpired(&env, &card)?;
        if amount > card.principal_left {
            return Err(Error::InsufficientBalance);
        }

        card.principal_left -= amount;
        card.redeemed_principal = card
            .redeemed_principal
            .checked_add(amount)
            .ok_or(Error::Overflow)?;

        // Cumulative-target bonus release: floor(bonus_total * redeemed /
        // principal_total), sweeping the rounding remainder when the card
        // is fully redeemed so the merchant eventually gets every stroop.
        let target = if card.principal_left == 0 {
            card.bonus_total
        } else {
            mul_div_floor(card.bonus_total, card.redeemed_principal, card.principal_total)?
        };
        let bonus_now = if target > card.bonus_released {
            target - card.bonus_released
        } else {
            0 // top-up enlarged the pool; release pauses, never reverses
        };
        card.bonus_released += bonus_now;
        card.bonus_left -= bonus_now;
        if card.principal_left == 0 {
            card.status = CardStatus::Exhausted;
        }
        let total = amount.checked_add(bonus_now).ok_or(Error::Overflow)?;
        let principal_left = card.principal_left;
        let merchant = card.merchant.clone();
        let token = card.token.clone();
        // State first, transfer second; a failed transfer reverts everything.
        Self::save(&env, card_id, &card);
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &merchant, &total);
        Redeemed {
            card_id,
            principal: amount,
            bonus: bonus_now,
            principal_left,
        }
        .publish(&env);
        Ok(total)
    }

    /// Recipient passes the card to someone else (regifting). The merchant
    /// and all balances stay the same.
    pub fn regift(
        env: Env,
        recipient: Address,
        card_id: u64,
        new_recipient: Address,
    ) -> Result<(), Error> {
        recipient.require_auth();
        let mut card = Self::load(&env, card_id)?;
        if recipient != card.recipient {
            return Err(Error::InvalidParty);
        }
        Self::require_active_unexpired(&env, &card)?;
        if new_recipient == card.merchant
            || new_recipient == card.recipient
            || new_recipient == env.current_contract_address()
        {
            return Err(Error::InvalidParty);
        }
        card.recipient = new_recipient.clone();
        card.regift_count = card.regift_count.checked_add(1).ok_or(Error::Overflow)?;
        Self::save(&env, card_id, &card);
        Regifted {
            card_id,
            from: recipient,
            to: new_recipient,
        }
        .publish(&env);
        Ok(())
    }

    /// Cancel a card early. Both the sender and the current recipient must
    /// sign, so a sender cannot unilaterally take a gift back and a lost
    /// recipient key only delays refunds until expiry. Unspent principal
    /// returns to the sender, unreleased bonus to the merchant.
    pub fn cancel(env: Env, card_id: u64) -> Result<(), Error> {
        let card = Self::load(&env, card_id)?;
        card.sender.require_auth();
        card.recipient.require_auth();
        Self::require_active_unexpired(&env, &card)?;
        Self::close(&env, card_id, card, CardStatus::Cancelled)
    }

    /// After expiry, anyone may trigger the give-back: unspent principal to
    /// the sender, unreleased bonus to the merchant. Permissionless on
    /// purpose — the caller cannot redirect the money.
    pub fn expire_refund(env: Env, card_id: u64) -> Result<(), Error> {
        let card = Self::load(&env, card_id)?;
        if card.status != CardStatus::Active {
            return Err(Error::CardNotActive);
        }
        if env.ledger().timestamp() < card.expires_at {
            return Err(Error::NotYetExpired);
        }
        Self::close(&env, card_id, card, CardStatus::ExpiredRefunded)
    }

    pub fn get_card(env: Env, card_id: u64) -> Result<Card, Error> {
        Self::load(&env, card_id)
    }

    /// Number of cards ever created; also the id of the most recent card.
    pub fn card_count(env: Env) -> u64 {
        Self::next_id(&env) - 1
    }

    // ---- internals ----

    fn next_id(env: &Env) -> u64 {
        env.storage()
            .persistent()
            .get(&DataKey::NextId)
            .unwrap_or(1)
    }

    fn load(env: &Env, card_id: u64) -> Result<Card, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Card(card_id))
            .ok_or(Error::NotFound)
    }

    fn save(env: &Env, card_id: u64, card: &Card) {
        let key = DataKey::Card(card_id);
        env.storage().persistent().set(&key, card);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        // Keep the contract instance and code alive alongside its cards.
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    fn require_active_unexpired(env: &Env, card: &Card) -> Result<(), Error> {
        if card.status != CardStatus::Active {
            return Err(Error::CardNotActive);
        }
        if env.ledger().timestamp() >= card.expires_at {
            return Err(Error::CardExpired);
        }
        Ok(())
    }

    /// Transfer `amount` from `from` into the contract and return how much
    /// actually arrived, so fee-on-transfer or otherwise non-standard
    /// tokens can never inflate the card's credited balance.
    fn pull(env: &Env, token: &Address, from: &Address, amount: i128) -> Result<i128, Error> {
        let client = token::Client::new(env, token);
        let me = env.current_contract_address();
        let before = client.balance(&me);
        client.transfer(from, &me, &amount);
        let received = client
            .balance(&me)
            .checked_sub(before)
            .ok_or(Error::Overflow)?;
        if received <= 0 {
            return Err(Error::NothingReceived);
        }
        Ok(received)
    }

    fn close(env: &Env, card_id: u64, mut card: Card, status: CardStatus) -> Result<(), Error> {
        let to_sender = card.principal_left;
        let to_merchant = card.bonus_left;
        card.principal_left = 0;
        card.bonus_left = 0;
        card.status = status;
        let token = card.token.clone();
        let sender = card.sender.clone();
        let merchant = card.merchant.clone();
        Self::save(env, card_id, &card);
        let client = token::Client::new(env, &token);
        let me = env.current_contract_address();
        if to_sender > 0 {
            client.transfer(&me, &sender, &to_sender);
        }
        if to_merchant > 0 {
            client.transfer(&me, &merchant, &to_merchant);
        }
        CardClosed {
            card_id,
            status,
            refunded_to_sender: to_sender,
            refunded_to_merchant: to_merchant,
        }
        .publish(env);
        Ok(())
    }
}

/// floor(a * b / den) for non-negative a, b and positive den, computed as
/// (a / den) * b + ((a % den) * b) / den so the intermediate products stay
/// far below the i128 ceiling for any realistic token supply.
fn mul_div_floor(a: i128, b: i128, den: i128) -> Result<i128, Error> {
    if den <= 0 || a < 0 || b < 0 {
        return Err(Error::InvalidAmount);
    }
    let hi = (a / den).checked_mul(b).ok_or(Error::Overflow)?;
    let lo = (a % den)
        .checked_mul(b)
        .ok_or(Error::Overflow)?
        / den;
    hi.checked_add(lo).ok_or(Error::Overflow)
}

#[cfg(test)]
mod test;
