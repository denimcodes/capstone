use anchor_lang::prelude::*;

use crate::Marketplace;

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct InitMarketplace<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Marketplace::INIT_SPACE,
        seeds = [b"marketplace", seed.to_le_bytes().as_ref()],
        bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitMarketplace<'info> {
    pub fn init_marketplace(
        &mut self,
        seed: u64,
        fee_percent: u8,
        bumps: InitMarketplaceBumps,
    ) -> Result<()> {
        self.marketplace.set_inner(Marketplace {
            seed,
            fee_percent,
            bump: bumps.marketplace,
        });

        Ok(())
    }
}

pub fn handler(ctx: Context<InitMarketplace>, seed: u64, fee_percent: u8) -> Result<()> {
    ctx.accounts.init_marketplace(seed, fee_percent, ctx.bumps)
}
