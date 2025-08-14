use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Membership {
    pub creator: Pubkey,
    #[max_len(50)]
    pub name: String,
    pub price: u64,
    pub nft_mint: Pubkey,
    pub tier: u8,
    pub bump: u8,
}
