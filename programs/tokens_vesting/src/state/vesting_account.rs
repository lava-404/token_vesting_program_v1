use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VestingAccount {
  pub beneficiary: Pubkey,
  pub start_time: i64,
  pub end_time: i64,
  pub total_amount: u64,
  pub claimed_amount: u64,
  pub vault: Pubkey,
  pub bump: u8,

}