use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Donation {
    pub creator: Pubkey,
    pub supporter: Pubkey,
    pub amount: u64,
    pub created_at: i64,
}
