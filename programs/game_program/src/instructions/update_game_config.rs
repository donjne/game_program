use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct UpdateGameConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED, game_config.token_mint.as_ref()],
        bump = game_config.bump,
        has_one = authority @ GameError::UnauthorizedAdmin
    )]
    pub game_config: Account<'info, GameConfig>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct UpdateGameConfigParams {
    pub min_bet: Option<u64>,
    pub max_bet: Option<u64>,
    pub house_edge_bps: Option<u16>,
    pub payout_multipliers: Option<[u32; MAX_PAYOUT_TIERS]>,
    pub house_weight_bps: Option<u16>,
    pub player_weight_bps: Option<u16>,
}

pub fn handler(ctx: Context<UpdateGameConfig>, params: UpdateGameConfigParams) -> Result<()> {
    let game_config = &mut ctx.accounts.game_config;
    let clock = Clock::get()?;
    let mut update_type = String::new();

    if let Some(min_bet) = params.min_bet {
        require!(
            min_bet >= MIN_BET_FLOOR,
            GameError::InvalidBetAmount
        );

        require!(
            min_bet < game_config.max_bet,
            GameError::InvalidBetAmount
        );
        
        game_config.min_bet = min_bet;
        update_type.push_str("min_bet,");
        msg!("Updated min_bet to: {}", min_bet);
    }

    if let Some(max_bet) = params.max_bet {
        require!(
            max_bet > game_config.min_bet,
            GameError::InvalidBetAmount
        );
        
        game_config.max_bet = max_bet;
        update_type.push_str("max_bet,");
        msg!("Updated max_bet to: {}", max_bet);
    }

    if let Some(house_edge_bps) = params.house_edge_bps {
        require!(
            house_edge_bps <= MAX_HOUSE_EDGE_BPS,
            GameError::PayoutCalculationError
        );
        
        game_config.house_edge_bps = house_edge_bps;
        update_type.push_str("house_edge,");
        msg!("Updated house_edge_bps to: {}", house_edge_bps);
    }

    if let Some(payout_multipliers) = params.payout_multipliers {
        let has_nonzero = payout_multipliers.iter().any(|&m| m > 0);
        require!(
            has_nonzero,
            GameError::PayoutCalculationError
        );

        if payout_multipliers[0] > 0 {
            for i in 1..game_config.n as usize {
                if i < MAX_PAYOUT_TIERS {
                    require!(
                        payout_multipliers[i] <= payout_multipliers[i - 1],
                        GameError::PayoutCalculationError
                    );
                }
            }
        }
        
        game_config.payout_multipliers = payout_multipliers;
        update_type.push_str("payout_multipliers,");
        msg!("Updated payout_multipliers");
    }

    if let Some(house_weight_bps) = params.house_weight_bps {
        let total_weight = house_weight_bps
            .checked_add(game_config.player_weight_bps)
            .ok_or(GameError::MathOverflow)?;
        
        require!(
            total_weight <= BPS_DECIMALS,
            GameError::PayoutCalculationError
        );
        
        game_config.house_weight_bps = house_weight_bps;
        update_type.push_str("house_weight,");
        msg!("Updated house_weight_bps to: {}", house_weight_bps);
    }

    if let Some(player_weight_bps) = params.player_weight_bps {
        let total_weight = game_config.house_weight_bps
            .checked_add(player_weight_bps)
            .ok_or(GameError::MathOverflow)?;
        
        require!(
            total_weight <= BPS_DECIMALS,
            GameError::PayoutCalculationError
        );
        
        game_config.player_weight_bps = player_weight_bps;
        update_type.push_str("player_weight,");
        msg!("Updated player_weight_bps to: {}", player_weight_bps);
    }

    emit_cpi!(GameConfigUpdated {
        game_config: game_config.key(),
        authority: ctx.accounts.authority.key(),
        update_type,
        timestamp: clock.unix_timestamp,
    });

    msg!("Game config updated successfully!");

    Ok(())
}