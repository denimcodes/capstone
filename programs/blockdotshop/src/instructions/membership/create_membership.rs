use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

use crate::Membership;

#[derive(Accounts)]
pub struct CreateMembership<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        init,
        payer = creator,
        mint::decimals = 0,
        mint::authority = creator,
        mint::token_program = token_program
    )]
    pub nft_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = creator,
        space = 8 + Membership::INIT_SPACE,
        seeds = [b"membership", creator.key().as_ref(), nft_mint.key().as_ref()],
        bump
    )]
    pub membership: Account<'info, Membership>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> CreateMembership<'info> {
    pub fn create_membership(
        &mut self,
        name: String,
        price: u64,
        tier: u8,
        bumps: CreateMembershipBumps,
    ) -> Result<()> {
        self.membership.set_inner(Membership {
            creator: self.creator.key(),
            name,
            price,
            nft_mint: self.nft_mint.key(),
            tier,
            bump: bumps.membership,
        });

        Ok(())
    }
}

pub fn handler(ctx: Context<CreateMembership>, name: String, price: u64, tier: u8) -> Result<()> {
    ctx.accounts
        .create_membership(name, price, tier, ctx.bumps)?;

    Ok(())
}
