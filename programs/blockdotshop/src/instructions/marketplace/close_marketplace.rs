use anchor_lang::prelude::*;

use crate::Marketplace;

#[derive(Accounts)]
pub struct CloseMarketplace<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        close = admin,
        seeds = [b"marketplace", marketplace.seed.to_le_bytes().as_ref()],
        bump = marketplace.bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    pub system_program: Program<'info, System>,
}

pub fn handler(_ctx: Context<CloseMarketplace>) -> Result<()> {
    Ok(())
}
