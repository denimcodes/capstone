use anchor_lang::prelude::*;

use crate::{Marketplace, Profile};

#[derive(Accounts)]
pub struct CreateProfile<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        init,
        payer = creator,
        space = 8 + Profile::INIT_SPACE,
        seeds = [b"profile", creator.key().as_ref(), marketplace.key().as_ref()],
        bump
    )]
    pub profile: Account<'info, Profile>,
    #[account(
        seeds = [b"marketplace", marketplace.seed.to_le_bytes().as_ref()],
        bump = marketplace.bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    pub system_program: Program<'info, System>,
}

impl<'info> CreateProfile<'info> {
    pub fn create_profile(&mut self, uri: String, bumps: CreateProfileBumps) -> Result<()> {
        self.profile.set_inner(Profile {
            creator: self.creator.key(),
            created_at: Clock::get()?.unix_timestamp,
            updated_at: Clock::get()?.unix_timestamp,
            uri,
            bump: bumps.profile,
        });

        Ok(())
    }
}

pub fn handler(ctx: Context<CreateProfile>, uri: String) -> Result<()> {
    ctx.accounts.create_profile(uri, ctx.bumps)
}
