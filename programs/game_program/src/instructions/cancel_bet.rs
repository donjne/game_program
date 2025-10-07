use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct CancelBet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,
    #[account(
        seeds = [GAME_CONFIG_SEED, token_mint.key().as_ref()],
        bump = game_config.bump,
        has_one = token_mint @ GameError::InvalidTokenMint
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
        constraint = house_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint
    )]
    pub house_token_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = player_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint,
        constraint = player_token_account.owner == player.key() @ GameError::UnauthorizedPlayer
    )]
    pub player_token_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        close = player,
        constraint = bet_account.player == player.key() @ GameError::UnauthorizedPlayer,
        constraint = bet_account.game_config == game_config.key() @ GameError::InvalidGameConfig,
        constraint = bet_account.house_wallet == house_wallet.key() @ GameError::InvalidHouseWallet,
        constraint = bet_account.is_pending() @ GameError::BetAlreadyResolved
    )]
    pub bet_account: Account<'info, BetAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CancelBetParams {
    pub reason: String,
}

pub fn handler(ctx: Context<CancelBet>, params: CancelBetParams) -> Result<()> {
    let house_wallet = &mut ctx.accounts.house_wallet;
    let bet_account = &ctx.accounts.bet_account;
    let token_mint = &ctx.accounts.token_mint;
    let clock = Clock::get()?;

    let refund_amount = bet_account.bet_amount;
    let game_config_key = ctx.accounts.game_config.key();
    let seeds = &[
        HOUSE_WALLET_SEED,
        game_config_key.as_ref(),
        &[house_wallet.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.house_token_account.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.player_token_account.to_account_info(),
                authority: house_wallet.to_account_info(),
            },
            signer_seeds,
        ),
        refund_amount,
        token_mint.decimals,
    )?;

    house_wallet.release_reserved_funds(bet_account.reserved_amount)?;

    house_wallet.total_balance = house_wallet.total_balance
        .checked_sub(refund_amount)
        .ok_or(GameError::MathUnderflow)?;

    emit_cpi!(BetCancelled {
        bet_account: bet_account.key(),
        player: ctx.accounts.player.key(),
        refund_amount,
        reason: params.reason.clone(),
        timestamp: clock.unix_timestamp,
    });

    msg!("Bet cancelled successfully!");
    msg!("Refund amount: {} tokens", refund_amount);
    msg!("Reason: {}", params.reason);

    Ok(())
}

