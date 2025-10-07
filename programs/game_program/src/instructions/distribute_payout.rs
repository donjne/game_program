use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct DistributePayout<'info> {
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
        constraint = house_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint,
        constraint = house_token_account.owner == house_wallet.key() @ GameError::InvalidTokenAccountOwner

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
        constraint = bet_account.player == player.key() @ GameError::UnauthorizedPlayer,
        constraint = bet_account.game_config == game_config.key() @ GameError::InvalidGameConfig,
        constraint = bet_account.house_wallet == house_wallet.key() @ GameError::InvalidHouseWallet,
        constraint = bet_account.status == BetStatus::Won @ GameError::BetNotResolved
    )]
    pub bet_account: Account<'info, BetAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<DistributePayout>) -> Result<()> {
    let house_wallet = &mut ctx.accounts.house_wallet;
    let bet_account = &mut ctx.accounts.bet_account;
    let token_mint = &ctx.accounts.token_mint;
    let clock = Clock::get()?;

    let payout_amount = bet_account.payout_amount;

    require!(
        payout_amount > 0,
        GameError::InvalidBetAmount
    );

    require!(
        house_wallet.total_balance >= payout_amount,
        GameError::InsufficientHouseFunds
    );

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
        payout_amount,
        token_mint.decimals,
    )?;

    house_wallet.record_payout(payout_amount)?;

    bet_account.mark_settled()?;

    emit_cpi!(PayoutDistributed {
        bet_account: bet_account.key(),
        player: ctx.accounts.player.key(),
        amount: payout_amount,
        house_balance_after: house_wallet.total_balance,
        timestamp: clock.unix_timestamp,
    });

    msg!("Payout distributed successfully!");
    msg!("Player: {}", ctx.accounts.player.key());
    msg!("Amount: {} tokens", payout_amount);
    msg!("House balance after: {} tokens", house_wallet.total_balance);

    Ok(())
}