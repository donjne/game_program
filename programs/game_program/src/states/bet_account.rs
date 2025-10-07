use super::*;

#[account]
#[derive(InitSpace)]
pub struct BetAccount {
    pub player: Pubkey,
    pub game_config: Pubkey,
    pub house_wallet: Pubkey,
    pub player_choice: u8,
    pub bet_amount: u64,
    pub timestamp: i64,
    pub randomness_account: Pubkey,
    pub commit_slot: u64,
    pub status: BetStatus,
    pub revealed_random_value: [u8; 32],
    pub house_choice: u8,
    pub distance: u8,
    pub payout_amount: u64,
    pub reserved_amount: u64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Debug, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum BetStatus {
    Pending,
    Revealed,
    Won,
    Lost,
    Settled,
}

impl BetAccount {
    pub fn is_pending(&self) -> bool {
        self.status == BetStatus::Pending
    }

    pub fn is_revealed(&self) -> bool {
        self.status == BetStatus::Revealed
    }

    pub fn is_resolved(&self) -> bool {
        matches!(self.status, BetStatus::Won | BetStatus::Lost)
    }

    pub fn is_settled(&self) -> bool {
        self.status == BetStatus::Settled
    }

    pub fn mark_revealed(&mut self, random_value: [u8; 32]) {
        self.revealed_random_value = random_value;
        self.status = BetStatus::Revealed;
    }

    pub fn resolve(
        &mut self,
        house_choice: u8,
        distance: u8,
        payout: u64,
    ) -> Result<()> {
        require!(
            self.is_revealed(),
            GameError::BetNotRevealed
        );
        
        self.house_choice = house_choice;
        self.distance = distance;
        self.payout_amount = payout;

        self.status = if payout > 0 {
            BetStatus::Won
        } else {
            BetStatus::Lost
        };
        
        Ok(())
    }

    pub fn mark_settled(&mut self) -> Result<()> {
        require!(
            self.is_resolved(),
            GameError::BetNotResolved
        );
        
        self.status = BetStatus::Settled;
        Ok(())
    }

    pub fn derive_house_choice(random_value: &[u8; 32], n: u8) -> u8 {
        let random_u64 = u64::from_le_bytes([
            random_value[0],
            random_value[1],
            random_value[2],
            random_value[3],
            random_value[4],
            random_value[5],
            random_value[6],
            random_value[7],
        ]);
        
        (random_u64 % n as u64) as u8
    }
}