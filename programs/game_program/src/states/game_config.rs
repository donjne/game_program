use super::*;

#[account]
#[derive(InitSpace)]
pub struct GameConfig {
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub n: u8,
    pub min_bet: u64,
    pub max_bet: u64,
    pub house_edge_bps: u16,
    pub payout_multipliers: [u32; MAX_PAYOUT_TIERS],
    pub house_weight_bps: u16,
    pub player_weight_bps: u16,
    pub is_active: bool,
    pub total_games: u64,
    pub total_volume: u64,
    pub bump: u8,
}

impl GameConfig {
    pub fn is_valid_choice(&self, choice: u8) -> bool {
        choice < self.n
    }

    pub fn is_valid_bet_amount(&self, amount: u64) -> bool {
        amount >= self.min_bet && amount <= self.max_bet
    }
    
    pub fn get_payout_multiplier(&self, distance: u8) -> u32 {
        let idx = distance as usize;
        if idx < MAX_PAYOUT_TIERS {
            self.payout_multipliers[idx]
        } else {
            0 
        }
    }

    pub fn calculate_distance(&self, choice1: u8, choice2: u8) -> u8 {
        if choice1 > choice2 {
            choice1 - choice2
        } else {
            choice2 - choice1
        }
    }

    pub fn calculate_circular_distance(&self, choice1: u8, choice2: u8) -> u8 {
        let linear_dist = self.calculate_distance(choice1, choice2);
        let wrap_dist = self.n - linear_dist;
        linear_dist.min(wrap_dist)
    }
}