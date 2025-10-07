use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct ToggleGameStatus<'info> {
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED, game_config.token_mint.as_ref()],
        bump = game_config.bump,
        has_one = authority @ GameError::UnauthorizedAdmin
    )]
    pub game_config: Account<'info, GameConfig>,
}

pub fn handler(ctx: Context<ToggleGameStatus>, is_active: bool) -> Result<()> {
    let game_config = &mut ctx.accounts.game_config;
    let clock = Clock::get()?;

    game_config.is_active = is_active;

    emit_cpi!(GameStatusToggled {
        game_config: game_config.key(),
        authority: ctx.accounts.authority.key(),
        is_active,
        timestamp: clock.unix_timestamp,
    });

    msg!("Game status toggled!");
    msg!("New status: {}", if is_active { "ACTIVE" } else { "PAUSED" });

    Ok(())
}