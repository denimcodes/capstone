use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{Donation, Profile};

#[derive(Accounts)]
pub struct SendDonation<'info> {
    #[account(mut)]
    pub supporter: Signer<'info>,
    /// CHECK: This is safe
    #[account(mut)]
    pub creator: AccountInfo<'info>,
    #[account(
        seeds = [b"profile", creator.key().as_ref()],
        bump = profile.bump,
    )]
    pub profile: Account<'info, Profile>,
    #[account(
        init,
        payer = supporter,
        space = 8 + Donation::INIT_SPACE,
    )]
    pub donation: Account<'info, Donation>,
    pub system_program: Program<'info, System>,
}

impl<'info> SendDonation<'info> {
    pub fn init_donation(&mut self, amount: u64) -> Result<()> {
        self.donation.set_inner(Donation {
            creator: self.creator.key(),
            supporter: self.supporter.key(),
            amount,
            created_at: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
    pub fn send_donation(&mut self, amount: u64) -> Result<()> {
        let accounts = Transfer {
            from: self.supporter.to_account_info(),
            to: self.creator.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(self.system_program.to_account_info(), accounts);
        transfer(cpi_ctx, amount)?;

        Ok(())
    }
}

pub fn handler(ctx: Context<SendDonation>, amount: u64) -> Result<()> {
    ctx.accounts.init_donation(amount)?;
    ctx.accounts.send_donation(amount)?;

    Ok(())
}
