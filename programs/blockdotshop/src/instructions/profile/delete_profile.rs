use anchor_lang::prelude::*;

use crate::{Marketplace, Profile};

#[derive(Accounts)]
pub struct DeleteProfile<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        mut,
        close = creator,
        seeds = [b"profile", creator.key().as_ref(), marketplace.key().as_ref()],
        bump = profile.bump
    )]
    pub profile: Account<'info, Profile>,
    #[account(
        seeds = [b"marketplace", marketplace.seed.to_le_bytes().as_ref()],
        bump = marketplace.bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    pub system_program: Program<'info, System>,
}

pub fn handler(_ctx: Context<DeleteProfile>) -> Result<()> {
    Ok(())
}
