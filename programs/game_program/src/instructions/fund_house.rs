use super::*;

#[event_cpi]
#[derive(Accounts)]
pub struct FundHouse<'info> {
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
        constraint = authority_token_account.mint == token_mint.key() @ GameError::InvalidTokenMint
    )]
    pub authority_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<FundHouse>, amount: u64) -> Result<()> {
    let house_wallet = &mut ctx.accounts.house_wallet;
    let token_mint = &ctx.accounts.token_mint;
    let clock = Clock::get()?;
    
    require!(amount > 0, GameError::InvalidBetAmount);
    
    let balance_before = house_wallet.total_balance;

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
        amount,
        token_mint.decimals,
    )?;

    house_wallet.add_funds(amount)?;
    
    let available_funds = house_wallet.available_funds();
    
    emit_cpi!(HouseFunded {
        house_wallet: house_wallet.key(),
        authority: ctx.accounts.authority.key(),
        amount,
        new_balance: house_wallet.total_balance,
        available_funds,
        timestamp: clock.unix_timestamp,
    });
    
    msg!("House funded successfully!");
    msg!("Amount deposited: {} tokens", amount);
    msg!("Balance: {} → {}", balance_before, house_wallet.total_balance);
    
    Ok(())
}
