use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct SettleBet<'info> {
    pub settler: Signer<'info>,

    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED, game_config.token_mint.as_ref()],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(
        mut,
        seeds = [HOUSE_WALLET_SEED, game_config.key().as_ref()],
        bump = house_wallet.bump,
        constraint = house_wallet.game_config == game_config.key() @ GameError::InvalidGameConfig
    )]
    pub house_wallet: Account<'info, HouseWallet>,

    #[account(
        mut,
        constraint = bet_account.game_config == game_config.key() @ GameError::InvalidGameConfig,
        constraint = bet_account.house_wallet == house_wallet.key() @ GameError::InvalidHouseWallet,
        constraint = bet_account.is_pending() @ GameError::BetAlreadyResolved
    )]
    pub bet_account: Account<'info, BetAccount>,

    /// CHECK: Validated via Switchboard parse
    pub randomness_account_data: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<SettleBet>) -> Result<()> {
    let game_config = &mut ctx.accounts.game_config;
    let house_wallet = &mut ctx.accounts.house_wallet;
    let bet_account = &mut ctx.accounts.bet_account;
    let clock = Clock::get()?;

    require!(
        ctx.accounts.randomness_account_data.key() == bet_account.randomness_account,
        GameError::InvalidRandomnessAccount
    );

    let randomness_data_ref = VRFRequest::parse(
        ctx.accounts.randomness_account_data.data.borrow()
    )?;

    let revealed_random_value = VRFRequest::get_revealed_value(&*randomness_data_ref, clock.slot)?;

    bet_account.mark_revealed(revealed_random_value);

    let house_choice = BetAccount::derive_house_choice(&revealed_random_value, game_config.n);

    let distance = game_config.calculate_distance(bet_account.player_choice, house_choice);

    let multiplier = game_config.get_payout_multiplier(distance);

    let payout_amount = calculate_payout(
        bet_account.bet_amount,
        multiplier,
        game_config.house_weight_bps,
        game_config.player_weight_bps,
        bet_account.player_choice,
        house_choice,
    )?;

    bet_account.resolve(house_choice, distance, payout_amount)?;

    house_wallet.release_reserved_funds(bet_account.reserved_amount)?;

    if payout_amount > 0 {
        msg!("Player won {} tokens!", payout_amount);
    } else {
        house_wallet.record_loss(bet_account.bet_amount)?;
        msg!("Player lost. House keeps {} tokens", bet_account.bet_amount);
    }

    game_config.total_games = game_config.total_games
        .checked_add(1)
        .ok_or(GameError::MathOverflow)?;
    
    game_config.total_volume = game_config.total_volume
        .checked_add(bet_account.bet_amount)
        .ok_or(GameError::MathOverflow)?;

    let player_won = payout_amount > 0;

    emit_cpi!(BetSettled {
        bet_account: bet_account.key(),
        player: bet_account.player,
        revealed_random_value,
        house_choice,
        player_choice: bet_account.player_choice,
        distance,
        payout_amount,
        player_won,
        timestamp: clock.unix_timestamp,
    });

    msg!("Bet settled successfully!");
    msg!("Random Value: {:?}", revealed_random_value);
    msg!("House Choice: {}", house_choice);
    msg!("Player Choice: {}", bet_account.player_choice);
    msg!("Distance: {}", distance);
    msg!("Multiplier: {}x", multiplier as f64 / MULTIPLIER_DECIMALS as f64);
    msg!("Payout: {} tokens", payout_amount);
    msg!("Player {}", if player_won { "WON" } else { "LOST" });

    Ok(())
}

fn calculate_payout(
    bet_amount: u64,
    multiplier: u32,
    house_weight_bps: u16,
    player_weight_bps: u16,
    player_choice: u8,
    house_choice: u8,
) -> Result<u64> {
    if multiplier == 0 {
        return Ok(0);
    }

    let base_payout = (bet_amount as u128)
        .checked_mul(multiplier as u128)
        .ok_or(GameError::PayoutCalculationError)?
        .checked_div(MULTIPLIER_DECIMALS as u128)
        .ok_or(GameError::PayoutCalculationError)?;

    let final_payout = if player_choice == house_choice {
        base_payout
            .checked_mul(player_weight_bps as u128)
            .ok_or(GameError::PayoutCalculationError)?
            .checked_div(BPS_DECIMALS as u128)
            .ok_or(GameError::PayoutCalculationError)?
    } else {
        base_payout
    };

    require!(
        final_payout <= u64::MAX as u128,
        GameError::PayoutCalculationError
    );

    Ok(final_payout as u64)
}