use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct WithdrawHouseFunds<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        seeds = [GAME_CONFIG_SEED, token_mint.key().as_ref()],
        bump = game_config.bump,
        has_one = authority @ GameError::UnauthorizedAdmin,
        has_one = token_mint @ GameError::InvalidTokenMint
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(
        mut,
        seeds = [HOUSE_WALLET_SEED, game_config.key().as_ref()],
        bump = house_wallet.bump,
        has_one = authority @ GameError::UnauthorizedAdmin,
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
        constraint = authority_token_account.mint == token_mint.key() @ GameError::InvalidGameParameters
    )]
    pub authority_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<WithdrawHouseFunds>, amount: u64) -> Result<()> {
    let house_wallet = &mut ctx.accounts.house_wallet;
    let authority = &ctx.accounts.authority;
    let token_mint = &ctx.accounts.token_mint;
    let clock = Clock::get()?;

    require!(
        amount > 0,
        GameError::InvalidBetAmount
    );

    let max_withdrawable = house_wallet.max_withdrawable();

    require!(
        amount <= max_withdrawable,
        GameError::InsufficientFunds
    );

    require!(
        house_wallet.available_funds() >= amount,
        GameError::InsufficientHouseFunds
    );

    let available_after = house_wallet.available_funds()
        .checked_sub(amount)
        .ok_or(GameError::MathUnderflow)?;
    
    require!(
        available_after >= house_wallet.min_reserve,
        GameError::InsufficientHouseFunds
    );

    let balance_before = house_wallet.total_balance;
    let available_before = house_wallet.available_funds();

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
                to: ctx.accounts.authority_token_account.to_account_info(),
                authority: house_wallet.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
        token_mint.decimals,
    )?;

    house_wallet.total_balance = house_wallet.total_balance
        .checked_sub(amount)
        .ok_or(GameError::MathUnderflow)?;
    
    let available_after_final = house_wallet.available_funds();

    emit_cpi!(HouseWithdrawn {
        house_wallet: house_wallet.key(),
        authority: authority.key(),
        amount,
        new_balance: house_wallet.total_balance,
        available_funds: available_after_final,
        reserved_funds: house_wallet.reserved_funds,
        timestamp: clock.unix_timestamp,
    });
    
    msg!("House withdrawal successful!");
    msg!("Amount withdrawn: {} tokens", amount);
    msg!("Balance: {} → {}", balance_before, house_wallet.total_balance);
    msg!("Available: {} → {}", available_before, available_after_final);
    msg!("Reserved funds: {} tokens", house_wallet.reserved_funds);
    msg!("Min reserve: {} tokens", house_wallet.min_reserve);
    msg!("Max withdrawable remaining: {} tokens", house_wallet.max_withdrawable());
    
    Ok(())
}
