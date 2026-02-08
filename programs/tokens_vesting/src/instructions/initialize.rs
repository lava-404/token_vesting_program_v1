use anchor_lang::prelude::*;
use crate::ConfigAccount;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        seeds = [b"config"],
        bump,
        space = 8 + ConfigAccount::INIT_SPACE
    )]
    pub config: Account<'info, ConfigAccount>,

    #[account(
        init,
        payer = admin,
        seeds = [b"vault"],
        bump,
        space = 8
    )]
    /// CHECK: Vault PDA that stores SOL; program controls access via seeds.
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
  let config = &mut ctx.accounts.config;

  config.authority = ctx.accounts.admin.key();
  config.vault = ctx.accounts.vault.key();
  config.bump = ctx.bumps.config;

  let amount = 3_000_000_000; // 1 SOL

    let ix = anchor_lang::solana_program::system_instruction::transfer(
        &ctx.accounts.admin.key(),
        &ctx.accounts.vault.key(),
        amount,
    );

    anchor_lang::solana_program::program::invoke(
        &ix,
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;
  Ok(())
}