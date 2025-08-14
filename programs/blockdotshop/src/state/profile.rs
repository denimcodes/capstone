use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Profile {
    pub creator: Pubkey,
    pub created_at: i64,
    pub updated_at: i64,
    #[max_len(150)]
    pub uri: String,
    pub bump: u8,
}
