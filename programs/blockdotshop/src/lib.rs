#![allow(unexpected_cfgs, deprecated, ambiguous_glob_reexports)]

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("E8XhUyCo2se6er2N3LuuKF4Z2DjsmdPnY4Nmx8HUBxRG");

#[program]
pub mod block_dot_shop {
    use super::*;

    pub fn init_marketplace(
        ctx: Context<InitMarketplace>,
        seed: u64,
        fee_percent: u8,
    ) -> Result<()> {
        instructions::init_marketplace::handler(ctx, seed, fee_percent)
    }

    pub fn close_marketplace(ctx: Context<CloseMarketplace>) -> Result<()> {
        instructions::close_marketplace::handler(ctx)
    }

    pub fn create_profile(ctx: Context<CreateProfile>, uri: String) -> Result<()> {
        instructions::create_profile::handler(ctx, uri)
    }

    pub fn delete_profile(ctx: Context<DeleteProfile>) -> Result<()> {
        instructions::delete_profile::handler(ctx)
    }

    pub fn send_donation(ctx: Context<SendDonation>, amount: u64) -> Result<()> {
        instructions::send_donation::handler(ctx, amount)
    }

    pub fn create_membership(
        ctx: Context<CreateMembership>,
        name: String,
        price: u64,
        tier: u8,
    ) -> Result<()> {
        instructions::create_membership::handler(ctx, name, price, tier)
    }

    pub fn delete_membership(ctx: Context<DeleteMembership>) -> Result<()> {
        instructions::delete_membership::handler(ctx)
    }
}
