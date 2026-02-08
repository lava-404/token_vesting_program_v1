pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("Cnb27SXLPR5KMUJE8TmFpGXhDPHefhKkneyuKuQWaazc");

#[program]
pub mod tokens_vesting {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize(ctx)
    }

    pub fn initialize_vesting_account(ctx: Context<InitilizeVestingAccount>, start_time: i64, end_time: i64, total_amount: u64)-> Result<()>{
        instructions::initialize_vesting_account(ctx, start_time, end_time, total_amount)

    }

    pub fn claim_tokens(ctx: Context<ClaimTokens>)-> Result<()>{
        instructions::claim_tokens(ctx)

    }
}
