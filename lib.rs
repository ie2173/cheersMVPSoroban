#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracterror, contracttype, 
    Address, Env, String, Vec, token, symbol_short
};

// Error codes for the contract
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum TicketError {
    Unauthorized = 1,
    EventNotFound = 2,
    EventLocked = 3,
    SoldOut = 4,
    InsufficientFunds = 5,
    InvalidDate = 6,
    TicketOfficeClosed = 7,
    EventTooSoon = 8,
    RefundNotEligible = 9,
    CompNotEligible = 10,
    WithdrawTooEarly = 11,
    NoFundsToWithdraw = 12,
}

// Location details structure
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationDetails {
    pub venue: String,
    pub city: String,
    pub country: String,
}

// Ticket type information
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketType {
    pub name: String,
    pub price: i128,      // Price in USDC (6 decimals)
    pub capacity: u32,
    pub sold: u32,
}

// Event details structure
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventDetails {
    pub event_id: u32,
    pub name: String,
    pub owner: Address,
    pub event_date: u64,  // Unix timestamp
    pub location: LocationDetails,
    pub performers: Vec<String>,
    pub description: String,
    pub ticket_types: Vec<TicketType>,
    pub locked: bool,
}

// Storage keys
#[contracttype]
#[derive(Clone)]
pub enum StorageKey {
    ContractOwner,
    UsdcToken,
    EventCounter,
    Event(u32),                              // event_id -> EventDetails
    EventBalance(u32),                       // event_id -> balance
    Treasurer(u32),                          // event_id -> treasurer address
    TicketBalance(Address, u32, u32),        // (user, event_id, ticket_type) -> quantity
    FreeVoucher(Address, u32, u32),          // (user, event_id, ticket_type) -> bool
    CompedTicket(Address, u32, u32),         // (user, event_id, ticket_type) -> bool
    TicketOfficeOpen,
}

#[contract]
pub struct TicketOffice;

#[contractimpl]
impl TicketOffice {
    
    /// Initialize the contract
    pub fn initialize(
        env: Env,
        contract_owner: Address,
        usdc_token: Address,
    ) {
        // Ensure not already initialized
        if env.storage().instance().has(&StorageKey::ContractOwner) {
            panic!("Already initialized");
        }

        contract_owner.require_auth();

        env.storage().instance().set(&StorageKey::ContractOwner, &contract_owner);
        env.storage().instance().set(&StorageKey::UsdcToken, &usdc_token);
        env.storage().instance().set(&StorageKey::EventCounter, &0u32);
        env.storage().instance().set(&StorageKey::TicketOfficeOpen, &true);
        
        env.storage().instance().extend_ttl(5000000, 5000000);
    }

    /// Create a new event
    pub fn create_event(
        env: Env,
        name: String,
        event_date: u64,
        location: LocationDetails,
        performers: Vec<String>,
        description: String,
        ticket_types: Vec<TicketType>,
    ) -> u32 {
        // Check office is open
        let office_open: bool = env.storage().instance()
            .get(&StorageKey::TicketOfficeOpen)
            .unwrap_or(false);
        
        if !office_open {
            panic!("Ticket office is closed");
        }

        // Verify event is at least 3 days in the future
        let current_time = env.ledger().timestamp();
        if event_date < current_time + (86400 * 3) {
            panic!("Event must be created at least 3 days in advance");
        }

        // Get caller address
        let caller = env.current_contract_address(); // In production, get from invocation
        
        // Get and increment event counter
        let event_id: u32 = env.storage().instance()
            .get(&StorageKey::EventCounter)
            .unwrap_or(0);
        
        env.storage().instance().set(&StorageKey::EventCounter, &(event_id + 1));

        // Create event details
        let event = EventDetails {
            event_id,
            name,
            owner: caller.clone(),
            event_date,
            location,
            performers,
            description,
            ticket_types,
            locked: false,
        };

        // Store event
        env.storage().persistent().set(&StorageKey::Event(event_id), &event);
        env.storage().persistent().set(&StorageKey::EventBalance(event_id), &0i128);
        env.storage().persistent().set(&StorageKey::Treasurer(event_id), &caller);
        
        // Extend TTL
        env.storage().persistent().extend_ttl(&StorageKey::Event(event_id), 100000, 200000);

        event_id
    }

    /// Purchase a single ticket type
    pub fn purchase_ticket(
        env: Env,
        buyer: Address,
        event_id: u32,
        ticket_type_index: u32,
        quantity: u32,
    ) {
        buyer.require_auth();

        // Check office is open
        Self::require_office_open(&env);

        // Get event
        let mut event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();

        // Check event not locked
        if event.locked {
            panic!("Event is locked");
        }

        // Get ticket type
        let ticket_type = event.ticket_types.get(ticket_type_index).unwrap();
        
        // Check capacity
        if ticket_type.sold + quantity > ticket_type.capacity {
            panic!("Sold out");
        }

        // Calculate cost
        let total_cost = ticket_type.price * (quantity as i128);

        // Transfer USDC from buyer to contract
        let usdc_token: Address = env.storage().instance()
            .get(&StorageKey::UsdcToken)
            .unwrap();
        
        let token_client = token::Client::new(&env, &usdc_token);
        token_client.transfer(&buyer, &env.current_contract_address(), &total_cost);

        // Update event balance
        let current_balance: i128 = env.storage().persistent()
            .get(&StorageKey::EventBalance(event_id))
            .unwrap_or(0);
        
        env.storage().persistent().set(
            &StorageKey::EventBalance(event_id), 
            &(current_balance + total_cost)
        );

        // Update tickets sold
        let mut updated_ticket = ticket_type.clone();
        updated_ticket.sold += quantity;
        event.ticket_types.set(ticket_type_index, updated_ticket);
        env.storage().persistent().set(&StorageKey::Event(event_id), &event);

        // Update user's ticket balance
        let balance_key = StorageKey::TicketBalance(buyer.clone(), event_id, ticket_type_index);
        let current_tickets: u32 = env.storage().persistent()
            .get(&balance_key)
            .unwrap_or(0);
        
        env.storage().persistent().set(&balance_key, &(current_tickets + quantity));
    }

    /// Issue a complimentary ticket voucher
    pub fn comp_ticket(
        env: Env,
        caller: Address,
        event_id: u32,
        recipient: Address,
        ticket_type_index: u32,
    ) {
        caller.require_auth();
        
        // Verify caller is event owner or treasurer
        Self::require_admin(&env, &caller, event_id);

        // Get event and check not locked
        let event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        if event.locked {
            panic!("Event is locked");
        }

        // Set free voucher
        let voucher_key = StorageKey::FreeVoucher(recipient, event_id, ticket_type_index);
        env.storage().persistent().set(&voucher_key, &true);
    }

    /// Redeem a complimentary ticket
    pub fn redeem_comp(
        env: Env,
        user: Address,
        event_id: u32,
        ticket_type_index: u32,
    ) {
        user.require_auth();

        Self::require_office_open(&env);

        // Check voucher exists
        let voucher_key = StorageKey::FreeVoucher(user.clone(), event_id, ticket_type_index);
        let has_voucher: bool = env.storage().persistent()
            .get(&voucher_key)
            .unwrap_or(false);
        
        if !has_voucher {
            panic!("No comp voucher");
        }

        // Get event and check not locked
        let mut event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        if event.locked {
            panic!("Event is locked");
        }

        // Remove voucher
        env.storage().persistent().remove(&voucher_key);

        // Mark as comped
        let comped_key = StorageKey::CompedTicket(user.clone(), event_id, ticket_type_index);
        env.storage().persistent().set(&comped_key, &true);

        // Add ticket to user's balance
        let balance_key = StorageKey::TicketBalance(user.clone(), event_id, ticket_type_index);
        let current_tickets: u32 = env.storage().persistent()
            .get(&balance_key)
            .unwrap_or(0);
        
        env.storage().persistent().set(&balance_key, &(current_tickets + 1));

        // Update tickets sold
        let ticket_type = event.ticket_types.get(ticket_type_index).unwrap();
        let mut updated_ticket = ticket_type.clone();
        updated_ticket.sold += 1;
        event.ticket_types.set(ticket_type_index, updated_ticket);
        env.storage().persistent().set(&StorageKey::Event(event_id), &event);
    }

    /// Lock an event (prevents sales, enables refunds)
    pub fn lock_event(
        env: Env,
        caller: Address,
        event_id: u32,
    ) {
        caller.require_auth();

        // Check if caller is contract owner, event owner, or treasurer
        let contract_owner: Address = env.storage().instance()
            .get(&StorageKey::ContractOwner)
            .unwrap();
        
        let event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        let treasurer: Address = env.storage().persistent()
            .get(&StorageKey::Treasurer(event_id))
            .unwrap();

        if caller != contract_owner && caller != event.owner && caller != treasurer {
            panic!("Unauthorized");
        }

        // Lock the event
        let mut updated_event = event.clone();
        updated_event.locked = true;
        env.storage().persistent().set(&StorageKey::Event(event_id), &updated_event);
    }

    /// Unlock an event (contract owner only)
    pub fn unlock_event(
        env: Env,
        caller: Address,
        event_id: u32,
    ) {
        caller.require_auth();

        let contract_owner: Address = env.storage().instance()
            .get(&StorageKey::ContractOwner)
            .unwrap();
        
        if caller != contract_owner {
            panic!("Unauthorized");
        }

        let event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();

        let mut updated_event = event.clone();
        updated_event.locked = false;
        env.storage().persistent().set(&StorageKey::Event(event_id), &updated_event);
    }

    /// Issue refund (when event is locked/cancelled)
    pub fn issue_refund(
        env: Env,
        user: Address,
        event_id: u32,
    ) {
        user.require_auth();

        Self::require_office_open(&env);

        // Get event
        let mut event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        if !event.locked {
            panic!("Event must be locked for refunds");
        }

        let mut total_refund: i128 = 0;

        // Calculate refund for all ticket types
        for (idx, ticket_type) in event.ticket_types.iter().enumerate() {
            // Check if ticket was comped (not eligible for refund)
            let comped_key = StorageKey::CompedTicket(user.clone(), event_id, idx as u32);
            let is_comped: bool = env.storage().persistent()
                .get(&comped_key)
                .unwrap_or(false);
            
            if is_comped {
                continue;
            }

            // Get user's ticket balance
            let balance_key = StorageKey::TicketBalance(user.clone(), event_id, idx as u32);
            let ticket_count: u32 = env.storage().persistent()
                .get(&balance_key)
                .unwrap_or(0);
            
            if ticket_count > 0 {
                // Calculate refund amount
                let refund_amount = ticket_type.price * (ticket_count as i128);
                total_refund += refund_amount;

                // Burn tickets (set balance to 0)
                env.storage().persistent().set(&balance_key, &0u32);

                // Update tickets sold
                let mut updated_ticket = ticket_type.clone();
                updated_ticket.sold = updated_ticket.sold.saturating_sub(ticket_count);
                event.ticket_types.set(idx as u32, updated_ticket);
            }
        }

        if total_refund == 0 {
            panic!("No tickets to refund");
        }

        // Update event
        env.storage().persistent().set(&StorageKey::Event(event_id), &event);

        // Update event balance
        let current_balance: i128 = env.storage().persistent()
            .get(&StorageKey::EventBalance(event_id))
            .unwrap_or(0);
        
        env.storage().persistent().set(
            &StorageKey::EventBalance(event_id),
            &(current_balance - total_refund)
        );

        // Transfer USDC refund to user
        let usdc_token: Address = env.storage().instance()
            .get(&StorageKey::UsdcToken)
            .unwrap();
        
        let token_client = token::Client::new(&env, &usdc_token);
        token_client.transfer(&env.current_contract_address(), &user, &total_refund);
    }

    /// Withdraw event funds (after event, with 5% fee)
    pub fn withdraw_funds(
        env: Env,
        caller: Address,
        event_id: u32,
    ) {
        caller.require_auth();

        Self::require_office_open(&env);

        // Get event
        let event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        // Check event has passed (at least 1 day after)
        let current_time = env.ledger().timestamp();
        if current_time < event.event_date + 86400 {
            panic!("Must wait 1 day after event");
        }

        // Check not locked
        if event.locked {
            panic!("Event is locked");
        }

        // Get treasurer
        let treasurer: Address = env.storage().persistent()
            .get(&StorageKey::Treasurer(event_id))
            .unwrap();

        // Verify caller is owner or treasurer
        if caller != event.owner && caller != treasurer {
            panic!("Unauthorized");
        }

        // Get event balance
        let balance: i128 = env.storage().persistent()
            .get(&StorageKey::EventBalance(event_id))
            .unwrap_or(0);
        
        if balance <= 0 {
            panic!("No funds to withdraw");
        }

        // Calculate amounts (95% to owner, 5% fee to contract owner)
        let fee = balance * 5 / 100;
        let payout = balance - fee;

        // Clear balance
        env.storage().persistent().set(&StorageKey::EventBalance(event_id), &0i128);

        // Lock event after withdrawal
        let mut updated_event = event.clone();
        updated_event.locked = true;
        env.storage().persistent().set(&StorageKey::Event(event_id), &updated_event);

        // Transfer funds
        let usdc_token: Address = env.storage().instance()
            .get(&StorageKey::UsdcToken)
            .unwrap();
        
        let contract_owner: Address = env.storage().instance()
            .get(&StorageKey::ContractOwner)
            .unwrap();

        let token_client = token::Client::new(&env, &usdc_token);
        token_client.transfer(&env.current_contract_address(), &contract_owner, &fee);
        token_client.transfer(&env.current_contract_address(), &event.owner, &payout);
    }

    /// Set treasurer for an event
    pub fn set_treasurer(
        env: Env,
        caller: Address,
        event_id: u32,
        treasurer: Address,
    ) {
        caller.require_auth();
        
        Self::require_admin(&env, &caller, event_id);
        Self::require_office_open(&env);

        let event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        if event.locked {
            panic!("Event is locked");
        }

        env.storage().persistent().set(&StorageKey::Treasurer(event_id), &treasurer);
    }

    // ===== View Functions =====

    /// Get event details
    pub fn get_event(env: Env, event_id: u32) -> EventDetails {
        env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap()
    }

    /// Get user's ticket balance
    pub fn get_ticket_balance(
        env: Env,
        user: Address,
        event_id: u32,
        ticket_type_index: u32,
    ) -> u32 {
        let balance_key = StorageKey::TicketBalance(user, event_id, ticket_type_index);
        env.storage().persistent()
            .get(&balance_key)
            .unwrap_or(0)
    }

    /// Get event balance
    pub fn get_event_balance(env: Env, event_id: u32) -> i128 {
        env.storage().persistent()
            .get(&StorageKey::EventBalance(event_id))
            .unwrap_or(0)
    }

    /// Check if user has a comp voucher
    pub fn has_voucher(
        env: Env,
        user: Address,
        event_id: u32,
        ticket_type_index: u32,
    ) -> bool {
        let voucher_key = StorageKey::FreeVoucher(user, event_id, ticket_type_index);
        env.storage().persistent()
            .get(&voucher_key)
            .unwrap_or(false)
    }

    /// Get current event counter
    pub fn get_event_counter(env: Env) -> u32 {
        env.storage().instance()
            .get(&StorageKey::EventCounter)
            .unwrap_or(0)
    }

    // ===== Internal Helper Functions =====

    fn require_office_open(env: &Env) {
        let office_open: bool = env.storage().instance()
            .get(&StorageKey::TicketOfficeOpen)
            .unwrap_or(false);
        
        if !office_open {
            panic!("Ticket office is closed");
        }
    }

    fn require_admin(env: &Env, caller: &Address, event_id: u32) {
        let event: EventDetails = env.storage().persistent()
            .get(&StorageKey::Event(event_id))
            .unwrap();
        
        let treasurer: Address = env.storage().persistent()
            .get(&StorageKey::Treasurer(event_id))
            .unwrap();

        if *caller != event.owner && *caller != treasurer {
            panic!("Unauthorized");
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn test_create_event() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(TicketOffice, ());
        let client = TicketOfficeClient::new(&env, &contract_id);

        let owner = Address::generate(&env);
        let usdc = Address::generate(&env);

        client.initialize(&owner, &usdc);

        let event_owner = Address::generate(&env);
        let location = LocationDetails {
            venue: String::from_str(&env, "Stadium"),
            city: String::from_str(&env, "San Francisco"),
            country: String::from_str(&env, "USA"),
        };

        let mut ticket_types = Vec::new(&env);
        ticket_types.push_back(TicketType {
            name: String::from_str(&env, "General Admission"),
            price: 50_000000, // 50 USDC
            capacity: 1000,
            sold: 0,
        });

        let performers = Vec::new(&env);
        
        let event_id = client.create_event(
            &String::from_str(&env, "Test Concert"),
            &(env.ledger().timestamp() + 86400 * 7), // 7 days from now
            &location,
            &performers,
            &String::from_str(&env, "A great concert"),
            &ticket_types,
        );

        assert_eq!(event_id, 0);
        assert_eq!(client.get_event_counter(), 1);
    }
}
