//! Stub TicketRegistry — event tickets as Stellar assets, with
//! anti-scalping rules enforced on-chain.
//!
//! The organiser (issuer) issues tickets for an event. Each ticket
//! records its event, its current holder, its face value, the price of
//! its last sale (if any), and whether it has been revoked.
//!
//! Rules enforced on-chain:
//! - Only the issuer can call `issue` and `revoke` (via `require_auth`).
//! - Only the current holder can call `transfer` (via `require_auth`).
//! - A transfer at a price above the ticket's face value fails, so a
//!   ticket can never be resold above its cap.
//! - A revoked ticket cannot be transferred, and `verify` reports it as
//!   revoked.
//! - `verify` reports one of four statuses — `Valid`, `AboveCap`,
//!   `Revoked`, or `NotFound` — together with the holder, face value,
//!   and last sale price, so door staff can check holder match, the
//!   resale cap, and revocation against the chain. (`AboveCap` is a
//!   defensive status: `transfer` refuses above-cap sales, so a ticket
//!   issued through this contract can only reach it if its recorded
//!   last sale price ever exceeds its face value.)
//!
//! Source only — this contract is NOT deployed anywhere, and no contract
//! address is claimed in this repo.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, Env, Map, String,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Issuer,
    Tickets,
}

/// One ticket in the registry.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub event_id: String,
    pub holder: Address,
    pub face_value: i128,
    pub last_sale_price: Option<i128>,
    pub revoked: bool,
}

/// The outcome of a door check.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum TicketStatus {
    Valid,
    AboveCap,
    Revoked,
    NotFound,
}

/// What `verify` returns: the status plus the details door staff need
/// (holder, face value, last sale price) when the ticket exists.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Verification {
    pub status: TicketStatus,
    pub holder: Option<Address>,
    pub face_value: Option<i128>,
    pub last_sale_price: Option<i128>,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    TicketExists = 3,
    TicketNotFound = 4,
    AboveCap = 5,
    Revoked = 6,
    InvalidFaceValue = 7,
    InvalidPrice = 8,
}

#[contract]
pub struct TicketRegistry;

/// Emitted by `init`.
#[contractevent(topics = ["init"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistryInitialized {
    #[topic]
    pub issuer: Address,
}

/// Emitted by `issue`.
#[contractevent(topics = ["issued"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketIssued {
    #[topic]
    pub ticket_id: String,
    pub event_id: String,
    pub holder: Address,
    pub face_value: i128,
}

/// Emitted by `transfer`.
#[contractevent(topics = ["transferred"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketTransferred {
    #[topic]
    pub ticket_id: String,
    pub from: Address,
    pub to: Address,
    pub price: i128,
}

/// Emitted by `revoke`.
#[contractevent(topics = ["revoked"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketRevoked {
    #[topic]
    pub ticket_id: String,
}

fn get_issuer(env: &Env) -> Result<Address, RegistryError> {
    env.storage()
        .instance()
        .get(&DataKey::Issuer)
        .ok_or(RegistryError::NotInitialized)
}

fn get_tickets(env: &Env) -> Map<String, Ticket> {
    env.storage()
        .instance()
        .get(&DataKey::Tickets)
        .unwrap_or(Map::new(env))
}

fn set_tickets(env: &Env, tickets: &Map<String, Ticket>) {
    env.storage().instance().set(&DataKey::Tickets, tickets);
}

fn get_ticket(env: &Env, ticket_id: &String) -> Result<Ticket, RegistryError> {
    get_tickets(env)
        .get(ticket_id.clone())
        .ok_or(RegistryError::TicketNotFound)
}

#[contractimpl]
impl TicketRegistry {
    /// Set the issuer (the event organiser). Can only be called once;
    /// the issuer must authorize the call.
    pub fn init(env: Env, issuer: Address) -> Result<(), RegistryError> {
        if env.storage().instance().has(&DataKey::Issuer) {
            return Err(RegistryError::AlreadyInitialized);
        }
        issuer.require_auth();
        let storage = env.storage().instance();
        storage.set(&DataKey::Issuer, &issuer);
        storage.set(&DataKey::Tickets, &Map::<String, Ticket>::new(&env));
        RegistryInitialized { issuer }.publish(&env);
        Ok(())
    }

    /// Issue a ticket. Issuer only. The ticket starts valid, held by
    /// `holder`, with no sale recorded yet. `face_value` must be
    /// positive; the ticket ID must not already exist.
    pub fn issue(
        env: Env,
        event_id: String,
        ticket_id: String,
        holder: Address,
        face_value: i128,
    ) -> Result<(), RegistryError> {
        let issuer = get_issuer(&env)?;
        issuer.require_auth();
        if face_value <= 0 {
            return Err(RegistryError::InvalidFaceValue);
        }
        let mut tickets = get_tickets(&env);
        if tickets.contains_key(ticket_id.clone()) {
            return Err(RegistryError::TicketExists);
        }
        tickets.set(
            ticket_id.clone(),
            Ticket {
                event_id: event_id.clone(),
                holder: holder.clone(),
                face_value,
                last_sale_price: None,
                revoked: false,
            },
        );
        set_tickets(&env, &tickets);
        TicketIssued {
            ticket_id,
            event_id,
            holder,
            face_value,
        }
        .publish(&env);
        Ok(())
    }

    /// Verify a ticket for the door. Returns the status plus the holder,
    /// face value, and last sale price when the ticket exists. A revoked
    /// ticket reports `Revoked`; a ticket whose last sale price exceeds
    /// its face value reports `AboveCap`; anything else that exists
    /// reports `Valid`; an unknown ID reports `NotFound`.
    pub fn verify(env: Env, ticket_id: String) -> Verification {
        match get_tickets(&env).get(ticket_id) {
            None => Verification {
                status: TicketStatus::NotFound,
                holder: None,
                face_value: None,
                last_sale_price: None,
            },
            Some(ticket) => {
                let status = if ticket.revoked {
                    TicketStatus::Revoked
                } else if let Some(price) = ticket.last_sale_price {
                    if price > ticket.face_value {
                        TicketStatus::AboveCap
                    } else {
                        TicketStatus::Valid
                    }
                } else {
                    TicketStatus::Valid
                };
                Verification {
                    status,
                    holder: Some(ticket.holder),
                    face_value: Some(ticket.face_value),
                    last_sale_price: ticket.last_sale_price,
                }
            }
        }
    }

    /// Transfer a ticket to a new holder. Only the current holder can
    /// call this (via `require_auth`). The price must be non-negative
    /// and at or below the ticket's face value — a resale above the cap
    /// fails. A revoked ticket cannot be transferred. On success the
    /// holder is updated and the sale price is recorded.
    pub fn transfer(
        env: Env,
        ticket_id: String,
        new_holder: Address,
        price: i128,
    ) -> Result<(), RegistryError> {
        let mut ticket = get_ticket(&env, &ticket_id)?;
        if ticket.revoked {
            return Err(RegistryError::Revoked);
        }
        ticket.holder.require_auth();
        if price < 0 {
            return Err(RegistryError::InvalidPrice);
        }
        if price > ticket.face_value {
            return Err(RegistryError::AboveCap);
        }
        let from = ticket.holder.clone();
        ticket.holder = new_holder.clone();
        ticket.last_sale_price = Some(price);
        let mut tickets = get_tickets(&env);
        tickets.set(ticket_id.clone(), ticket);
        set_tickets(&env, &tickets);
        TicketTransferred {
            ticket_id,
            from,
            to: new_holder,
            price,
        }
        .publish(&env);
        Ok(())
    }

    /// Revoke a ticket. Issuer only. A revoked ticket stays in the
    /// registry but `verify` reports it as revoked and it can no longer
    /// be transferred.
    pub fn revoke(env: Env, ticket_id: String) -> Result<(), RegistryError> {
        let issuer = get_issuer(&env)?;
        issuer.require_auth();
        let mut ticket = get_ticket(&env, &ticket_id)?;
        ticket.revoked = true;
        let mut tickets = get_tickets(&env);
        tickets.set(ticket_id.clone(), ticket);
        set_tickets(&env, &tickets);
        TicketRevoked { ticket_id }.publish(&env);
        Ok(())
    }

    // -- Views --

    pub fn issuer(env: Env) -> Result<Address, RegistryError> {
        get_issuer(&env)
    }

    pub fn ticket(env: Env, ticket_id: String) -> Option<Ticket> {
        get_tickets(&env).get(ticket_id)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Env, String as SorobanString};

    fn setup(env: &Env) -> (Address, TicketRegistryClient<'_>, Address) {
        env.mock_all_auths();
        let contract_id = env.register(TicketRegistry, ());
        let client = TicketRegistryClient::new(env, &contract_id);
        let issuer = Address::generate(env);
        client.init(&issuer);
        (contract_id, client, issuer)
    }

    fn issue_ticket(
        client: &TicketRegistryClient<'_>,
        env: &Env,
        holder: &Address,
    ) -> SorobanString {
        let ticket_id = SorobanString::from_str(env, "STB-2026-00417");
        client.issue(
            &SorobanString::from_str(env, "neon-static"),
            &ticket_id,
            holder,
            &45,
        );
        ticket_id
    }

    #[test]
    fn init_sets_issuer_and_init_twice_fails() {
        let env = Env::default();
        let (_, client, issuer) = setup(&env);
        assert_eq!(client.issuer(), issuer);
        assert_eq!(
            client.try_init(&issuer),
            Err(Ok(RegistryError::AlreadyInitialized))
        );
    }

    #[test]
    fn issue_stores_ticket_and_verify_returns_valid() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        let stored = client.ticket(&ticket_id).unwrap();
        assert_eq!(stored.holder, holder);
        assert_eq!(stored.face_value, 45);
        assert_eq!(stored.last_sale_price, None);
        assert_eq!(stored.revoked, false);
        let verification = client.verify(&ticket_id);
        assert_eq!(verification.status, TicketStatus::Valid);
        assert_eq!(verification.holder, Some(holder));
        assert_eq!(verification.face_value, Some(45));
        assert_eq!(verification.last_sale_price, None);
    }

    #[test]
    fn verify_unknown_ticket_returns_not_found() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let verification = client.verify(&SorobanString::from_str(&env, "STB-00000"));
        assert_eq!(verification.status, TicketStatus::NotFound);
        assert_eq!(verification.holder, None);
        assert_eq!(verification.face_value, None);
    }

    #[test]
    fn issue_twice_fails() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        assert_eq!(
            client.try_issue(
                &SorobanString::from_str(&env, "neon-static"),
                &ticket_id,
                &holder,
                &45,
            ),
            Err(Ok(RegistryError::TicketExists))
        );
    }

    #[test]
    fn issue_zero_face_value_fails() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        assert_eq!(
            client.try_issue(
                &SorobanString::from_str(&env, "neon-static"),
                &SorobanString::from_str(&env, "STB-2026-00001"),
                &holder,
                &0,
            ),
            Err(Ok(RegistryError::InvalidFaceValue))
        );
    }

    #[test]
    fn transfer_at_cap_succeeds_and_updates_holder() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let buyer = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        client.transfer(&ticket_id, &buyer, &45);
        let stored = client.ticket(&ticket_id).unwrap();
        assert_eq!(stored.holder, buyer);
        assert_eq!(stored.last_sale_price, Some(45));
        let verification = client.verify(&ticket_id);
        assert_eq!(verification.status, TicketStatus::Valid);
        assert_eq!(verification.holder, Some(buyer));
    }

    #[test]
    fn transfer_below_cap_succeeds() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let buyer = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        client.transfer(&ticket_id, &buyer, &30);
        assert_eq!(client.ticket(&ticket_id).unwrap().holder, buyer);
        assert_eq!(client.verify(&ticket_id).status, TicketStatus::Valid);
    }

    #[test]
    fn transfer_above_cap_fails_and_holder_unchanged() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let buyer = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        assert_eq!(
            client.try_transfer(&ticket_id, &buyer, &90),
            Err(Ok(RegistryError::AboveCap))
        );
        assert_eq!(client.ticket(&ticket_id).unwrap().holder, holder);
        assert_eq!(client.ticket(&ticket_id).unwrap().last_sale_price, None);
    }

    #[test]
    fn non_holder_cannot_transfer() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        let buyer = Address::generate(&env);
        // No authorization mocked for the transfer call, so the current
        // holder's require_auth must fail.
        assert!(client
            .mock_auths(&[])
            .try_transfer(&ticket_id, &buyer, &45)
            .is_err());
        assert_eq!(client.ticket(&ticket_id).unwrap().holder, holder);
    }

    #[test]
    fn revoke_makes_verify_return_revoked_and_blocks_transfer() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let buyer = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        client.revoke(&ticket_id);
        let verification = client.verify(&ticket_id);
        assert_eq!(verification.status, TicketStatus::Revoked);
        assert_eq!(
            client.try_transfer(&ticket_id, &buyer, &45),
            Err(Ok(RegistryError::Revoked))
        );
    }

    #[test]
    fn non_issuer_cannot_issue() {
        let env = Env::default();
        let (_, client, issuer) = setup(&env);
        let holder = Address::generate(&env);
        // No authorization mocked for the issue call, so the issuer's
        // require_auth must fail and no ticket is created.
        assert!(client
            .mock_auths(&[])
            .try_issue(
                &SorobanString::from_str(&env, "neon-static"),
                &SorobanString::from_str(&env, "STB-2026-00417"),
                &holder,
                &45,
            )
            .is_err());
        assert_eq!(client.issuer(), issuer);
        assert!(client
            .ticket(&SorobanString::from_str(&env, "STB-2026-00417"))
            .is_none());
    }

    #[test]
    fn non_issuer_cannot_revoke() {
        let env = Env::default();
        let (_, client, _) = setup(&env);
        let holder = Address::generate(&env);
        let ticket_id = issue_ticket(&client, &env, &holder);
        // No authorization mocked for the revoke call, so the issuer's
        // require_auth must fail and the ticket stays valid.
        assert!(client
            .mock_auths(&[])
            .try_revoke(&ticket_id)
            .is_err());
        assert_eq!(client.verify(&ticket_id).status, TicketStatus::Valid);
    }
}
