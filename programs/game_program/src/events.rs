use super::*;

#[event]
pub struct GameInitialized {
    pub game_config: Pubkey,
    pub house_wallet: Pubkey,
    pub authority: Pubkey,
    pub n: u8,
    pub min_bet: u64,
    pub max_bet: u64,
    pub house_edge_bps: u16,
    pub timestamp: i64,
}

#[event]
pub struct HouseFunded {
    pub house_wallet: Pubkey,
    pub authority: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub available_funds: u64,
    pub timestamp: i64,
}

#[event]
pub struct HouseWithdrawn {
    pub house_wallet: Pubkey,
    pub authority: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub available_funds: u64,
    pub reserved_funds: u64,
    pub timestamp: i64,
}

#[event]
pub struct BetPlaced {
    pub bet_account: Pubkey,
    pub player: Pubkey,
    pub game_config: Pubkey,
    pub player_choice: u8,
    pub bet_amount: u64,
    pub randomness_account: Pubkey,
    pub commit_slot: u64,
    pub reserved_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct BetSettled {
    pub bet_account: Pubkey,
    pub player: Pubkey,
    pub revealed_random_value: [u8; 32],
    pub house_choice: u8,
    pub player_choice: u8,
    pub distance: u8,
    pub payout_amount: u64,
    pub player_won: bool,
    pub timestamp: i64,
}

#[event]
pub struct PayoutDistributed {
    pub bet_account: Pubkey,
    pub player: Pubkey,
    pub amount: u64,
    pub house_balance_after: u64,
    pub timestamp: i64,
}

#[event]
pub struct BetClosed {
    pub bet_account: Pubkey,
    pub player: Pubkey,
    pub rent_reclaimed: u64,
    pub timestamp: i64,
}

#[event]
pub struct GameConfigUpdated {
    pub game_config: Pubkey,
    pub authority: Pubkey,
    pub update_type: String,
    pub timestamp: i64,
}

#[event]
pub struct GameStatusToggled {
    pub game_config: Pubkey,
    pub authority: Pubkey,
    pub is_active: bool,
    pub timestamp: i64,
}

#[event]
pub struct BetCancelled {
    pub bet_account: Pubkey,
    pub player: Pubkey,
    pub refund_amount: u64,
    pub reason: String,
    pub timestamp: i64,
}


