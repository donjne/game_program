use anchor_lang::prelude::*;
use anchor_spl::{token::{transfer_checked, TransferChecked, Mint, Token, TokenAccount}, associated_token::AssociatedToken};
use switchboard_on_demand::{RandomnessAccountData, program_id::{ON_DEMAND_MAINNET_PID, ON_DEMAND_DEVNET_PID}};
use std::cell::Ref;

pub mod errors;
pub mod instructions;
pub mod states;
pub mod events;
pub mod constants;

pub use errors::GameError;
pub use instructions::*;
pub use states::*;
pub use events::*;
pub use constants::*;

#[cfg(not(feature = "no-entrypoint"))]
use solana_security_txt::security_txt;

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "Game Program",
    project_url: "URL Coming soon",
    contacts: "email:davidjrn247@gmail.com",
    policy: "Build quality software.",
    source_code: "https://github.com/donjne/game_program",
    source_release: "v1.0.0",
    auditors: "David J.N",
    acknowledgements: "Aryan"
}

declare_id!("49BARZ8AXEnW8gYeeaP4ph3bW3gB3hAJiib6BeAKtCBS");

#[program]
pub mod gaming_platform {
    use super::*;

    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        params: InitializeGameParams,
    ) -> Result<()> {
        instructions::initialize_game::handler(ctx, params)
    }

    pub fn fund_house(ctx: Context<FundHouse>, amount: u64) -> Result<()> {
        instructions::fund_house::handler(ctx, amount)
    }

    pub fn withdraw_house_funds(ctx: Context<WithdrawHouseFunds>, amount: u64) -> Result<()> {
        instructions::withdraw_house_funds::handler(ctx, amount)
    }

    pub fn place_bet(
        ctx: Context<PlaceBet>,
        randomness_account: Pubkey,
        slot: u64,
        params: PlaceBetParams,
    ) -> Result<()> {
        instructions::place_bet::handler(ctx, randomness_account, slot, params)
    }

    pub fn settle_bet(ctx: Context<SettleBet>) -> Result<()> {
        instructions::settle_bet::handler(ctx)
    }

    pub fn distribute_payout(ctx: Context<DistributePayout>) -> Result<()> {
        instructions::distribute_payout::handler(ctx)
    }

    pub fn close_bet(ctx: Context<CloseBet>) -> Result<()> {
        instructions::close_bet::handler(ctx)
    }

    pub fn update_game_config(
        ctx: Context<UpdateGameConfig>,
        params: UpdateGameConfigParams,
    ) -> Result<()> {
        instructions::update_game_config::handler(ctx, params)
    }

    pub fn toggle_game_status(ctx: Context<ToggleGameStatus>, is_active: bool) -> Result<()> {
        instructions::toggle_game_status::handler(ctx, is_active)
    }

    pub fn cancel_bet(ctx: Context<CancelBet>, params: CancelBetParams) -> Result<()> {
        instructions::cancel_bet::handler(ctx, params)
    }

}
