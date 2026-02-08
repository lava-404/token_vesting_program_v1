use anchor_lang::prelude::*;

use crate::{ConfigAccount, VestingAccount, error::VestingError};
use anchor_lang::solana_program::{
  program::invoke_signed,
  system_instruction,
};
#[derive(Accounts)]

pub struct ClaimTokens <'info> {
  #[account(mut)]
  pub beneficiary: Signer<'info>,

  #[account(mut)]
  /// CHECK:` doc comment explaining why no checks through types are necessary
  pub admin: UncheckedAccount<'info>,

  #[account(mut)]
  pub vesting_account: Account<'info, VestingAccount>,

  #[account(
    constraint = config.authority.key() == admin.key()
  )]
  pub config: Account<'info, ConfigAccount>,

  #[account(
    mut,
    seeds = [b"vault"],
    bump
)]
  /// CHECK: Vault PDA that stores SOL; program controls access via seeds.
  pub vault: UncheckedAccount<'info>,

  pub system_program: Program<'info, System>
}

pub fn claim_tokens(ctx: Context<ClaimTokens>) -> Result<()> {
  require!(
    ctx.accounts.vesting_account.beneficiary.key() == ctx.accounts.beneficiary.key(),
    VestingError::Unauthorized
  );

  require!(
    ctx.accounts.vault.key() == ctx.accounts.config.vault,
    VestingError::InvalidVault
);

  let vesting_account = &mut ctx.accounts.vesting_account;
  let now: i64 = Clock::get()?.unix_timestamp;
  require!(
    vesting_account.end_time <= now,
    VestingError::TimePending
  );



  let duration = vesting_account.end_time - vesting_account.start_time;
  let elapsed = now - vesting_account.start_time;

  let unlocked = (vesting_account.total_amount as u128)
      * (elapsed as u128)
      / (duration as u128);

  let unlocked = unlocked as u64;

  let claimable = unlocked
      .saturating_sub(vesting_account.claimed_amount);

  require!(claimable > 0, VestingError::NothingToClaim);

  vesting_account.claimed_amount += claimable;

  let seeds: &[&[u8]] = &[
    b"vault".as_ref(),
    &[ctx.bumps.vault],
  ];


  invoke_signed(
      &system_instruction::transfer(
          &ctx.accounts.vault.key(),
          &ctx.accounts.beneficiary.key(),
          claimable,
      ),
      &[
          ctx.accounts.vault.to_account_info(),
          ctx.accounts.beneficiary.to_account_info(),
          ctx.accounts.system_program.to_account_info(),
      ],
      &[seeds],
  )?;
  Ok(())
}