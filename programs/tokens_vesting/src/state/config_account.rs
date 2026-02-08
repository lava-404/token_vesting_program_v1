use anchor_lang::prelude::*;
#[account]
#[derive(InitSpace)]

pub struct ConfigAccount {
  pub authority: Pubkey,
  pub vault: Pubkey,
  pub bump: u8,
}