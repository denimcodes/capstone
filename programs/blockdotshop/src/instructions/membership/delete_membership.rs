use anchor_lang::prelude::*;
use anchor_spl::token_interface::{close_account, CloseAccount, Mint, TokenInterface};

use crate::Membership;

#[derive(Accounts)]
pub struct DeleteMembership<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        mint::token_program = token_program
    )]
    pub nft_mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        close = creator,
        seeds = [b"membership", creator.key().as_ref(), nft_mint.key().as_ref()],
        bump = membership.bump
    )]
    pub membership: Account<'info, Membership>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> DeleteMembership<'info> {
    pub fn close_mint(&mut self) -> Result<()> {
        let accounts = CloseAccount {
            account: self.nft_mint.to_account_info(),
            destination: self.creator.to_account_info(),
            authority: self.creator.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(self.token_program.to_account_info(), accounts);
        close_account(cpi_ctx)
    }
}

pub fn handler(ctx: Context<DeleteMembership>) -> Result<()> {
    ctx.accounts.close_mint()
}
