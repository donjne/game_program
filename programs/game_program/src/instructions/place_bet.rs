use super::*;

#[event_cpi]
#[derive(Accounts)]
#[instruction(randomness_account: Pubkey, slot: u64)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        seeds = [GAME_CONFIG_SEED, token_mint.key().as_ref()],
        bump = game_config.bump,
        has_one = token_mint @ GameError::InvalidTokenMint,
        constraint = game_config.is_active @ GameError::GameInactive
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(
        mut,
        seeds = [HOUSE_WALLET_SEED, game_config.key().as_ref()],
        bump = house_wallet.bump,
        constraint = house_wallet.game_config == game_config.key() @ GameError::InvalidGameConfig
    )]
    pub house_wallet: Account<'info, HouseWallet>,

    pub token_mint: Account<'info, Mint>,

    #[account(
        mut,
        constraint = house_token_account.key() == house_wallet.token_account @ GameError::InvalidTokenAccount,
        constraint = house_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint,
    )]
    pub house_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = player_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint,
        constraint = player_token_account.owner == player.key() @ GameError::UnauthorizedPlayer
    )]
    pub player_token_account: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = player,
        space = 8 + BetAccount::INIT_SPACE,
        seeds = [
            BET_SEED,
            player.key().as_ref(),
            game_config.key().as_ref(),
            &slot.to_le_bytes()  
        ],
        bump
    )]
    pub bet_account: Account<'info, BetAccount>,

    /// CHECK: Validated in handler via Switchboard parse
    pub randomness_account_data: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PlaceBetParams {
    pub player_choice: u8,
    pub bet_amount: u64,
}

pub fn handler(
    ctx: Context<PlaceBet>,
    randomness_account: Pubkey,
    slot: u64,  
    params: PlaceBetParams,
) -> Result<()> {
    let game_config = &ctx.accounts.game_config;
    let house_wallet = &mut ctx.accounts.house_wallet;
    let bet_account = &mut ctx.accounts.bet_account;
    let token_mint = &ctx.accounts.token_mint;
    let clock = Clock::get()?;

    // require!(
    //     slot == clock.slot,
    //     GameError::InvalidGameParameters
    // );

    require!(
        game_config.is_valid_choice(params.player_choice),
        GameError::InvalidChoice
    );

    require!(
        game_config.is_valid_bet_amount(params.bet_amount),
        GameError::InvalidBetAmount
    );

    let randomness_data_ref = VRFRequest::parse(
        ctx.accounts.randomness_account_data.data.borrow()
    )?;

    // VRFRequest::validate_commitment(&*randomness_data_ref, clock.slot)?;

    let max_payout = calculate_max_payout(
        params.bet_amount,
        game_config.get_payout_multiplier(0),
    )?;

    require!(
        house_wallet.can_accept_bet(max_payout),
        GameError::InsufficientHouseFunds
    );

    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.player_token_account.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.house_token_account.to_account_info(),
                authority: ctx.accounts.player.to_account_info(),
            },
        ),
        params.bet_amount,
        token_mint.decimals,
    )?;

    house_wallet.reserve_for_bet(max_payout)?;
    house_wallet.add_funds(params.bet_amount)?;

    bet_account.player = ctx.accounts.player.key();
    bet_account.game_config = game_config.key();
    bet_account.house_wallet = house_wallet.key();
    bet_account.player_choice = params.player_choice;
    bet_account.bet_amount = params.bet_amount;
    bet_account.timestamp = clock.unix_timestamp;
    bet_account.randomness_account = randomness_account;
    bet_account.commit_slot = clock.slot;
    bet_account.status = BetStatus::Pending;
    bet_account.revealed_random_value = [0u8; 32];
    bet_account.house_choice = 0;
    bet_account.distance = 0;
    bet_account.payout_amount = 0;
    bet_account.reserved_amount = max_payout;
    bet_account.bump = ctx.bumps.bet_account;

    emit_cpi!(BetPlaced {
        bet_account: bet_account.key(),
        player: ctx.accounts.player.key(),
        game_config: game_config.key(),
        player_choice: params.player_choice,
        bet_amount: params.bet_amount,
        randomness_account,
        commit_slot: clock.slot,
        reserved_amount: max_payout,
        timestamp: clock.unix_timestamp,
    });

    msg!("Bet placed successfully!");
    msg!("Bet Account: {}", bet_account.key());
    msg!("Player: {}", ctx.accounts.player.key());
    msg!("Choice: {}", params.player_choice);
    msg!("Amount: {} tokens", params.bet_amount);
    msg!("Max payout: {} tokens", max_payout);
    msg!("Randomness Account: {}", randomness_account);
    msg!("Commit Slot: {}", clock.slot);

    Ok(())
}

fn calculate_max_payout(bet_amount: u64, max_multiplier: u32) -> Result<u64> {
    let payout = (bet_amount as u128)
        .checked_mul(max_multiplier as u128)
        .ok_or(GameError::PayoutCalculationError)?
        .checked_div(MULTIPLIER_DECIMALS as u128)
        .ok_or(GameError::PayoutCalculationError)?;
    
    require!(
        payout <= u64::MAX as u128,
        GameError::PayoutCalculationError
    );
    
    Ok(payout as u64)
}