use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + GameConfig::INIT_SPACE,
        seeds = [GAME_CONFIG_SEED, token_mint.key().as_ref()],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(
        init,
        payer = authority,
        space = 8 + HouseWallet::INIT_SPACE,
        seeds = [HOUSE_WALLET_SEED, game_config.key().as_ref()],
        bump
    )]
    pub house_wallet: Account<'info, HouseWallet>,
    pub token_mint: Account<'info, Mint>, 
    #[account(
        init,
        payer = authority,
        associated_token::mint = token_mint,
        associated_token::authority = house_wallet,
    )]
    pub house_token_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = authority_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint
    )]
    pub authority_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeGameParams {
    pub n: u8,
    pub min_bet: u64,
    pub max_bet: u64,
    pub house_edge_bps: u16,
    pub payout_multipliers: [u32; MAX_PAYOUT_TIERS],
    pub house_weight_bps: u16,
    pub player_weight_bps: u16,
    pub min_reserve: u64,
    pub initial_funding: u64,
}

pub fn handler(ctx: Context<InitializeGame>, params: InitializeGameParams) -> Result<()> {
    validate_params(&params)?;
    
    let game_config = &mut ctx.accounts.game_config;
    let house_wallet = &mut ctx.accounts.house_wallet;
    let authority = &ctx.accounts.authority;
    let token_mint = &ctx.accounts.token_mint;
    let clock = Clock::get()?;

    game_config.authority = authority.key();
    game_config.n = params.n;
    game_config.min_bet = params.min_bet;
    game_config.max_bet = params.max_bet;
    game_config.house_edge_bps = params.house_edge_bps;
    game_config.payout_multipliers = params.payout_multipliers;
    game_config.house_weight_bps = params.house_weight_bps;
    game_config.player_weight_bps = params.player_weight_bps;
    game_config.is_active = true;
    game_config.total_games = 0;
    game_config.total_volume = 0;
    game_config.token_mint = token_mint.key();
    game_config.bump = ctx.bumps.game_config;

    house_wallet.game_config = game_config.key();
    house_wallet.authority = authority.key();
    house_wallet.total_balance = 0; 
    house_wallet.reserved_funds = 0;
    house_wallet.min_reserve = params.min_reserve;
    house_wallet.token_account = ctx.accounts.house_token_account.key();
    house_wallet.active_bets = 0;
    house_wallet.total_collected = 0;
    house_wallet.total_paid_out = 0;
    house_wallet.net_profit = 0;
    house_wallet.total_bets_resolved = 0;
    house_wallet.bump = ctx.bumps.house_wallet;

    if params.initial_funding > 0 {
        transfer_checked(
            CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.authority_token_account.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.house_token_account.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                    },
                ),
                params.initial_funding,
                token_mint.decimals
            )?;
        house_wallet.add_funds(params.initial_funding)?;
    }

    emit_cpi!(GameInitialized {
        game_config: game_config.key(),
        house_wallet: house_wallet.key(),
        authority: authority.key(),
        n: params.n,
        min_bet: params.min_bet,
        max_bet: params.max_bet,
        house_edge_bps: params.house_edge_bps,
        timestamp: clock.unix_timestamp,
    });
    
    msg!("Game initialized successfully!");
    msg!("Game Config: {}", game_config.key());
    msg!("House Wallet: {}", house_wallet.key());
    msg!("N: {}, Min Bet: {}, Max Bet: {}", params.n, params.min_bet, params.max_bet);
    
    Ok(())
}

fn validate_params(params: &InitializeGameParams) -> Result<()> {
    require!(
        params.n >= 2 && params.n <= MAX_N as u8,
        GameError::InvalidChoice
    );

    require!(
        params.min_bet < params.max_bet,
        GameError::InvalidBetAmount
    );

    require!(
        params.min_bet >= 100_000, 
        GameError::InvalidBetAmount
    );

    require!(
        params.house_edge_bps <= 1000, 
        GameError::PayoutCalculationError
    );

    let total_weight = params.house_weight_bps
        .checked_add(params.player_weight_bps)
        .ok_or(GameError::MathOverflow)?;
    
    require!(
        total_weight <= BPS_DECIMALS,
        GameError::PayoutCalculationError
    );

    let has_nonzero = params.payout_multipliers.iter().any(|&m| m > 0);

    require!(
        has_nonzero,
        GameError::PayoutCalculationError
    );
    
    if params.payout_multipliers[0] > 0 {
        for i in 1..params.n as usize {
            if i < MAX_PAYOUT_TIERS {
                require!(
                    params.payout_multipliers[i] <= params.payout_multipliers[i - 1],
                    GameError::PayoutCalculationError
                );
            }
        }
    }
    
    Ok(())
}

