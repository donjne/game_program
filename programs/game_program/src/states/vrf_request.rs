use super::*;

pub struct VRFRequest;


impl VRFRequest {
    pub fn parse<'a>(account_data: Ref<'a, &mut [u8]>) -> Result<Ref<'a, RandomnessAccountData>> {
        RandomnessAccountData::parse(account_data)
            .map_err(|_| GameError::InvalidRandomnessAccount.into())
    }
    
    // pub fn validate_commitment(
    //     randomness_data: &RandomnessAccountData,
    //     current_slot: u64,
    // ) -> Result<()> {
    //     require!(
    //         randomness_data.seed_slot == current_slot.saturating_sub(1),
    //         GameError::InvalidRandomnessCommitment
    //     );
        
    //     Ok(())
    // }

    pub fn get_revealed_value(
        randomness_data: &RandomnessAccountData,
        current_slot: u64,
    ) -> Result<[u8; 32]> {
        randomness_data
            .get_value(current_slot)
            .map_err(|_| GameError::RandomnessNotResolved.into())
    }

    pub fn is_revealed(randomness_data: &RandomnessAccountData) -> bool {
        randomness_data.seed_slot > 0
    }
}

pub fn validate_randomness_account_owner(account_info: &AccountInfo) -> Result<()> {
    require!(
        account_info.owner == &ON_DEMAND_DEVNET_PID || account_info.owner == &ON_DEMAND_MAINNET_PID,
        GameError::InvalidRandomnessAccountOwner
    );
    
    Ok(())
}

