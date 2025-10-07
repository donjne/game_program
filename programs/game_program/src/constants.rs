use super::*;

pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
pub const HOUSE_WALLET_SEED: &[u8] = b"house_wallet";
pub const BET_SEED: &[u8] = b"bet";

pub const MAX_N: usize = 100; 
pub const MAX_PAYOUT_TIERS: usize = 50; 

pub const BPS_DECIMALS: u16 = 10000; 
pub const MULTIPLIER_DECIMALS: u32 = 10000; 

pub const DEFAULT_MIN_BET: u64 = 1_000_000; 
pub const DEFAULT_MAX_BET: u64 = 10_000_000_000; 
pub const DEFAULT_MIN_RESERVE: u64 = 100_000_000; 

pub const MIN_BET_FLOOR: u64 = 100_000; 
pub const MAX_HOUSE_EDGE_BPS: u16 = 1000; 