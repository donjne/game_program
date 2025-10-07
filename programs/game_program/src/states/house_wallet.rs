use super::*;

#[account]
#[derive(InitSpace)]
pub struct HouseWallet {
    pub game_config: Pubkey,
    pub authority: Pubkey,
    pub token_account: Pubkey,
    pub total_balance: u64,
    pub reserved_funds: u64,
    pub min_reserve: u64,
    pub active_bets: u64,
    pub total_collected: u64,
    pub total_paid_out: u64,
    pub net_profit: i64,
    pub total_bets_resolved: u64,
    pub bump: u8,
}

impl HouseWallet {
    pub fn available_funds(&self) -> u64 {
        self.total_balance.saturating_sub(self.reserved_funds)
    }

    pub fn can_accept_bet(&self, max_payout: u64) -> bool {
        let available = self.available_funds();
        available >= max_payout && 
        available.saturating_sub(max_payout) >= self.min_reserve
    }

    pub fn reserve_for_bet(&mut self, amount: u64) -> Result<()> {
        require!(
            self.can_accept_bet(amount),
            GameError::InsufficientHouseFunds
        );
        
        self.reserved_funds = self.reserved_funds
            .checked_add(amount)
            .ok_or(GameError::MathOverflow)?;
        
        self.active_bets = self.active_bets
            .checked_add(1)
            .ok_or(GameError::MathOverflow)?;
        
        Ok(())
    }

    pub fn release_reserved_funds(&mut self, amount: u64) -> Result<()> {
        self.reserved_funds = self.reserved_funds
            .checked_sub(amount)
            .ok_or(GameError::MathUnderflow)?;
        
        self.active_bets = self.active_bets
            .checked_sub(1)
            .ok_or(GameError::MathUnderflow)?;
        
        Ok(())
    }

    pub fn record_payout(&mut self, amount: u64) -> Result<()> {
        self.total_balance = self.total_balance
            .checked_sub(amount)
            .ok_or(GameError::InsufficientFunds)?;
        
        self.total_paid_out = self.total_paid_out
            .checked_add(amount)
            .ok_or(GameError::MathOverflow)?;
        
        self.total_bets_resolved = self.total_bets_resolved
            .checked_add(1)
            .ok_or(GameError::MathOverflow)?;
        
        self.update_net_profit()?;
        
        Ok(())
    }

    pub fn record_loss(&mut self, bet_amount: u64) -> Result<()> {
        self.total_collected = self.total_collected
            .checked_add(bet_amount)
            .ok_or(GameError::MathOverflow)?;
        
        self.total_bets_resolved = self.total_bets_resolved
            .checked_add(1)
            .ok_or(GameError::MathOverflow)?;
        
        self.update_net_profit()?;
        
        Ok(())
    }

    pub fn add_funds(&mut self, amount: u64) -> Result<()> {
        self.total_balance = self.total_balance
            .checked_add(amount)
            .ok_or(GameError::MathOverflow)?;
        Ok(())
    }

    pub fn max_withdrawable(&self) -> u64 {
        let available = self.available_funds();
        available.saturating_sub(self.min_reserve)
    }

    fn update_net_profit(&mut self) -> Result<()> {
        self.net_profit = (self.total_collected as i64)
            .checked_sub(self.total_paid_out as i64)
            .ok_or(GameError::MathOverflow)?;
        Ok(())
    }
}