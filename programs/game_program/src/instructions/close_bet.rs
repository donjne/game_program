use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct CloseBet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        seeds = [GAME_CONFIG_SEED, game_config.token_mint.as_ref()],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(
        mut,
        close = player,
        constraint = bet_account.player == player.key() @ GameError::UnauthorizedPlayer,
        constraint = bet_account.game_config == game_config.key() @ GameError::InvalidGameConfig,
        constraint = bet_account.is_settled() || bet_account.status == BetStatus::Lost @ GameError::BetNotResolved
    )]
    pub bet_account: Account<'info, BetAccount>,
}

pub fn handler(ctx: Context<CloseBet>) -> Result<()> {
    let bet_account = &ctx.accounts.bet_account;
    let player = &ctx.accounts.player;
    let clock = Clock::get()?;

    let rent_reclaimed = ctx.accounts.bet_account.to_account_info().lamports();

    emit_cpi!(BetClosed {
        bet_account: bet_account.key(),
        player: player.key(),
        rent_reclaimed,
        timestamp: clock.unix_timestamp,
    });

    msg!("Bet account closed successfully!");
    msg!("Bet Account: {}", bet_account.key());
    msg!("Player: {}", player.key());
    msg!("Rent reclaimed: {} lamports", rent_reclaimed);
    msg!("Status was: {:?}", bet_account.status);

    Ok(())
}