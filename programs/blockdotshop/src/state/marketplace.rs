use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Marketplace {
    pub seed: u64,
    pub fee_percent: u8,
    pub bump: u8,
}
