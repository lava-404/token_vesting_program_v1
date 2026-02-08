use anchor_lang::prelude::*;

use crate::{ConfigAccount, VestingAccount, error::VestingError};
#[derive(Accounts)]

pub struct InitilizeVestingAccount <'info> {
  #[account(
    mut,
  )]
  pub admin: Signer<'info>,

  #[account()]
  /// CHECK: Vault PDA that stores SOL; program controls access via seeds.
  pub beneficiary: UncheckedAccount<'info>,

  #[account(
    init,
    payer = admin,
    space = 8 + VestingAccount::INIT_SPACE,
    seeds = [b"vesting_account", beneficiary.key().as_ref()],
    bump
  )]
  pub vesting_account: Account<'info, VestingAccount>,

  #[account(constraint = config.authority == admin.key())]
  pub config: Account<'info, ConfigAccount>,

  pub system_program: Program<'info, System>

}

pub fn initialize_vesting_account(ctx: Context<InitilizeVestingAccount>, start_time: i64, end_time: i64, total_amount: u64) -> Result<()> {
  require!(
    ctx.accounts.admin.key() == ctx.accounts.config.authority,
    VestingError::Unauthorized
  );
  let vesting_account = &mut ctx.accounts.vesting_account;
  vesting_account.beneficiary = ctx.accounts.beneficiary.key();
  vesting_account.start_time = start_time;
  vesting_account.end_time = end_time;
  vesting_account.total_amount = total_amount;
  vesting_account.vault = ctx.accounts.config.vault;
  vesting_account.claimed_amount = 0;
  vesting_account.bump = ctx.bumps.vesting_account;

  Ok(())
}