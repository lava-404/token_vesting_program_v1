# Token Vesting Program

A Solana-based token vesting smart contract built with Anchor framework that enables administrators to create time-locked vesting schedules for beneficiaries. This program implements a linear vesting mechanism where tokens unlock progressively over time.

## 📋 Table of Contents

- [Overview](#overview)
- [Architecture](#architecture)
- [Program Structure](#program-structure)
- [Account Structures](#account-structures)
- [Instructions](#instructions)
- [Program Flow](#program-flow)
- [Testing](#testing)
- [Security Considerations](#security-considerations)

## 🎯 Overview

This vesting program allows a DAO or organization to:
- Create a centralized vault to hold SOL tokens
- Establish vesting schedules for multiple beneficiaries
- Enable beneficiaries to claim their vested tokens over time
- Maintain full administrative control over vesting creation

**Key Principle**: Vesting represents a promise from the organization to the contributor, not the other way around. Therefore, only admins can create vesting accounts.

## 🏗️ Architecture

```
Admin (Authority)
 |
 v
Vault PDA  ← holds SOL tokens (centralized treasury)
 |
 +--> VestingAccount(Alice)   ← individual vesting schedule
 |
 +--> VestingAccount(Bob)     ← individual vesting schedule
 |
 +--> VestingAccount(Carol)   ← individual vesting schedule

Each beneficiary independently calls claim() to withdraw unlocked tokens
```

### Program Derived Addresses (PDAs)

| PDA | Seeds | Purpose |
|-----|-------|---------|
| `config` | `["config"]` | Stores program configuration and admin authority |
| `vault` | `["vault"]` | Holds all SOL tokens for distribution |
| `vesting_account` | `["vesting_account", beneficiary_pubkey]` | Individual vesting schedule per user |

## 📁 Program Structure

### Account Structures

#### ConfigAccount

```rust
pub struct ConfigAccount {
  pub authority: Pubkey,  // Admin who controls the program
  pub vault: Pubkey,      // Reference to vault PDA
  pub bump: u8,           // PDA bump seed
}
```

#### VestingAccount

```rust
#[account]
#[derive(InitSpace)]
pub struct VestingAccount {
  pub beneficiary: Pubkey,    // Who can claim the tokens
  pub start_time: i64,        // Unix timestamp when vesting begins
  pub end_time: i64,          // Unix timestamp when vesting ends
  pub total_amount: u64,      // Total SOL allocated (in lamports)
  pub claimed_amount: u64,    // Amount already claimed (in lamports)
  pub vault: Pubkey,          // Reference to vault PDA
  pub bump: u8,               // PDA bump seed
}
```

**Space Calculation**: `8 + VestingAccount::INIT_SPACE`
- 8 bytes: Anchor discriminator
- 32 bytes: `beneficiary` (Pubkey)
- 8 bytes: `start_time` (i64)
- 8 bytes: `end_time` (i64)
- 8 bytes: `total_amount` (u64)
- 8 bytes: `claimed_amount` (u64)
- 32 bytes: `vault` (Pubkey)
- 1 byte: `bump` (u8)

**Total**: ~105 bytes

## 📝 Instructions

### 1. `initialize`

**Purpose**: Initialize the program's configuration and vault. This is called once during deployment.

**Accounts**:
```rust
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,              // Pays for account creation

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
    pub vault: UncheckedAccount<'info>,    // PDA to hold SOL

    pub system_program: Program<'info, System>,
}
```

**Logic**:
1. Creates `ConfigAccount` PDA with admin as authority
2. Creates `vault` PDA to hold tokens
3. Transfers 3 SOL from admin to vault (initial funding)
4. Stores vault address in config

**Arguments**: None

**Example Call**:
```typescript
await program.methods
  .initialize()
  .accounts({
    admin: adminKeypair.publicKey,
  })
  .rpc();
```

---

### 2. `initialize_vesting_account`

**Purpose**: Create a vesting schedule for a beneficiary. Only callable by admin.

**Accounts**:
```rust
#[derive(Accounts)]
pub struct InitilizeVestingAccount<'info> {
  #[account(mut)]
  pub admin: Signer<'info>,               // Must be config authority

  #[account()]
  pub beneficiary: UncheckedAccount<'info>,  // Future token recipient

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
```

**Logic**:
1. Verifies caller is the admin (via constraint)
2. Creates a new `VestingAccount` PDA for the beneficiary
3. Stores vesting parameters (start/end times, total amount)
4. Initializes `claimed_amount` to 0

**Arguments**:
- `start_time: i64` - Unix timestamp when vesting starts
- `end_time: i64` - Unix timestamp when vesting ends (full unlock)
- `total_amount: u64` - Total SOL in lamports to vest

**Constraints**:
- ✅ Only admin can create vesting accounts
- ✅ One vesting account per beneficiary (enforced by PDA seeds)

**Example Call**:
```typescript
const startTime = new anchor.BN(Math.floor(Date.now() / 1000)); // Current time
const endTime = new anchor.BN(startTime.toNumber() + 31536000);  // +1 year
const amount = new anchor.BN(3_000_000_000);                     // 3 SOL

await program.methods
  .initializeVestingAccount(startTime, endTime, amount)
  .accounts({
    admin: adminKeypair.publicKey,
    beneficiary: userKeypair.publicKey,
    config: configPDA,
  })
  .rpc();
```

---

### 3. `claim_tokens`

**Purpose**: Allow beneficiaries to claim their unlocked tokens. Implements linear vesting.

**Accounts**:
```rust
#[derive(Accounts)]
pub struct ClaimTokens<'info> {
  #[account(mut)]
  pub beneficiary: Signer<'info>,        // Must match vesting_account.beneficiary

  #[account(mut)]
  pub admin: UncheckedAccount<'info>,    // Referenced for validation

  #[account(mut)]
  pub vesting_account: Account<'info, VestingAccount>,

  #[account(constraint = config.authority.key() == admin.key())]
  pub config: Account<'info, ConfigAccount>,

  #[account(
    mut,
    seeds = [b"vault"],
    bump
  )]
  pub vault: UncheckedAccount<'info>,

  pub system_program: Program<'info, System>
}
```

**Logic**:

1. **Authorization Check**:
   ```rust
   require!(
     vesting_account.beneficiary == beneficiary.key(),
     VestingError::Unauthorized
   );
   ```

2. **Vault Validation**:
   ```rust
   require!(
     vault.key() == config.vault,
     VestingError::InvalidVault
   );
   ```

3. **Time Check**:
   ```rust
   let now = Clock::get()?.unix_timestamp;
   require!(
     vesting_account.end_time <= now,
     VestingError::TimePending
   );
   ```
   ⚠️ **Note**: Current implementation requires full vesting period to pass

4. **Linear Vesting Calculation**:
   ```rust
   let duration = end_time - start_time;
   let elapsed = now - start_time;
   
   // Unlocked = (total_amount * elapsed) / duration
   let unlocked = (total_amount as u128) * (elapsed as u128) / (duration as u128);
   let unlocked = unlocked as u64;
   
   // Claimable = unlocked - already_claimed
   let claimable = unlocked.saturating_sub(claimed_amount);
   ```

5. **Transfer Tokens**:
   ```rust
   invoke_signed(
     &system_instruction::transfer(
       &vault.key(),
       &beneficiary.key(),
       claimable,
     ),
     &[vault, beneficiary, system_program],
     &[&[b"vault", &[vault_bump]]]  // PDA signature
   )?;
   ```

6. **Update State**:
   ```rust
   vesting_account.claimed_amount += claimable;
   ```

**Arguments**: None

**Example Call**:
```typescript
await program.methods
  .claimTokens()
  .accounts({
    beneficiary: userKeypair.publicKey,
    admin: adminKeypair.publicKey,
    config: configPDA,
    vestingAccount: vestingAccountPDA,
    vault: vaultPDA,
  })
  .signers([userKeypair])
  .rpc();
```

## 🔄 Program Flow

### Complete Lifecycle

#### 🟢 **Step 1: Admin Initializes Treasury + Config**

**Who**: Admin/DAO  
**Action**: Call `initialize()`

**What Happens**:
- ✅ Creates `ConfigAccount` PDA
- ✅ Creates `vault` PDA
- ✅ Transfers 3 SOL to vault (initial funding)
- ✅ Sets admin as authority

**State After**:
```
ConfigAccount {
  authority: AdminPubkey,
  vault: VaultPDA,
  bump: X
}

Vault Balance: 3 SOL
```

---

#### 🟢 **Step 2: Admin Creates Vesting Schedules**

**Who**: Admin/DAO  
**Action**: Call `initialize_vesting_account()` for each beneficiary

**What Happens**:
- ✅ Creates `VestingAccount` PDA for Alice
- ✅ Stores: beneficiary, start_time, end_time, total_amount
- ✅ Sets claimed_amount = 0
- ⚠️ **No tokens move** (they're already in vault)

**State After**:
```
VestingAccount(Alice) {
  beneficiary: AlicePubkey,
  start_time: 1770557935,
  end_time: 2770557935,
  total_amount: 1_000_000_000,  // 1 SOL
  claimed_amount: 0,
  vault: VaultPDA
}

Vault Balance: 3 SOL (unchanged)
```

Repeat for Bob, Carol, etc.

---

#### 🟡 **Step 3: Time Passes**

**Who**: Nobody  
**Action**: ⏳ Wait

**What Happens**:
- Users do nothing
- Blockchain is passive (no automatic unlocking)
- Vesting schedule exists on-chain, but requires manual claiming

**State**: Unchanged (vault holds tokens, vesting schedules exist)

---

#### 🟢 **Step 4: Beneficiary Claims**

**Who**: Alice (beneficiary)  
**Action**: Call `claim_tokens()`

**What Happens**:

1. **Reads** `VestingAccount(Alice)`
2. **Checks** `signer == beneficiary` ✅
3. **Calculates**:
   ```
   now = 2270557935
   elapsed = now - start_time = 500_000_000
   duration = end_time - start_time = 1_000_000_000
   
   unlocked = (1_000_000_000 * 500_000_000) / 1_000_000_000
            = 500_000_000 lamports (0.5 SOL)
   
   claimable = unlocked - claimed_amount
             = 500_000_000 - 0
             = 500_000_000 lamports
   ```

4. **Transfers**: `Vault → Alice` (0.5 SOL)
5. **Updates**: `claimed_amount = 500_000_000`

**State After**:
```
VestingAccount(Alice) {
  claimed_amount: 500_000_000  // Updated
}

Vault Balance: 2.5 SOL
Alice Balance: +0.5 SOL
```

Alice can call `claim_tokens()` again later to claim more as time progresses.

---

### 📦 Final Architecture Flow

```
┌─────────────────────────────────────────────────────┐
│  ADMIN (DAO/Organization)                           │
│  - Controls all vesting creation                    │
│  - Funds the vault                                  │
└───────────┬─────────────────────────────────────────┘
            │
            │ initialize()
            ▼
    ┌───────────────┐
    │ ConfigAccount │
    │ authority: Admin
    │ vault: VaultPDA│
    └───────┬───────┘
            │
            │ initialize_vesting_account()
            ▼
    ┌─────────────────────┐
    │   Vault PDA         │  ← Holds 3 SOL
    │   (Treasury)        │
    └──┬───┬───┬──────────┘
       │   │   │
       │   │   └──────────────────────┐
       │   │                          │
       │   └───────────┐              │
       │               │              │
       ▼               ▼              ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│VestingAccount│ │VestingAccount│ │VestingAccount│
│   (Alice)    │ │    (Bob)     │ │   (Carol)    │
│ total: 1 SOL │ │ total: 1 SOL │ │ total: 1 SOL │
│ claimed: 0   │ │ claimed: 0   │ │ claimed: 0   │
└──────┬───────┘ └──────┬───────┘ └──────┬───────┘
       │                │                │
       │ claim_tokens() │ claim_tokens() │ claim_tokens()
       ▼                ▼                ▼
    [Users independently withdraw their unlocked tokens]
```

## 🧪 Testing

### Test Suite Structure

```typescript
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TokensVesting } from "../target/types/tokens_vesting";
import { PublicKey } from "@solana/web3.js";

describe("tokens_vesting", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.tokensVesting as Program<TokensVesting>;
  const admin = provider.wallet;
  const user = anchor.web3.Keypair.generate();

  // Derive PDAs
  const [vestingAccountPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("vesting_account"), user.publicKey.toBuffer()],
    program.programId
  );

  const [configPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("config")],
    program.programId
  );

  const [vaultPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault")],
    program.programId
  );

  it("Initializes program", async () => {
    await program.methods
      .initialize()
      .accounts({
        admin: admin.publicKey,
      })
      .rpc();
    
    // Verify config and vault were created
    const config = await program.account.configAccount.fetch(configPDA);
    assert.equal(config.authority.toString(), admin.publicKey.toString());
    
    const vaultBalance = await provider.connection.getBalance(vaultPDA);
    assert.equal(vaultBalance, 3_000_000_000); // 3 SOL
  });

  it("Creates vesting account", async () => {
    const startTime = new anchor.BN(1770557935);
    const endTime = new anchor.BN(2770557935);
    const totalAmount = new anchor.BN(3_000_000_000);

    await program.methods
      .initializeVestingAccount(startTime, endTime, totalAmount)
      .accounts({
        beneficiary: user.publicKey,
        admin: admin.publicKey,
        config: configPDA,
      })
      .rpc();

    // Verify vesting account
    const vestingAccount = await program.account.vestingAccount.fetch(
      vestingAccountPDA
    );
    assert.equal(vestingAccount.beneficiary.toString(), user.publicKey.toString());
    assert.equal(vestingAccount.totalAmount.toString(), totalAmount.toString());
    assert.equal(vestingAccount.claimedAmount.toString(), "0");
  });

  it("Claims tokens", async () => {
    const initialBalance = await provider.connection.getBalance(user.publicKey);

    await program.methods
      .claimTokens()
      .accounts({
        beneficiary: user.publicKey,
        admin: admin.publicKey,
        config: configPDA,
        vestingAccount: vestingAccountPDA,
        vault: vaultPDA,
      })
      .signers([user])
      .rpc();

    // Verify balances
    const finalBalance = await provider.connection.getBalance(user.publicKey);
    const vestingAccount = await program.account.vestingAccount.fetch(
      vestingAccountPDA
    );
    
    assert.ok(finalBalance > initialBalance);
    assert.ok(vestingAccount.claimedAmount.toNumber() > 0);
  });
});
```

### Running Tests

```bash
# Build the program
anchor build

# Run tests
anchor test

# Run tests with logs
anchor test --skip-local-validator -- --nocapture
```

## 🔒 Security Considerations

### ✅ Implemented Security Features

1. **Authorization Checks**:
   - Only admin can create vesting accounts
   - Only beneficiary can claim their tokens
   - Vault validation on every claim

2. **PDA Usage**:
   - Vault controlled by program (no private key exposure)
   - One vesting account per beneficiary (enforced by seeds)

3. **Overflow Protection**:
   - Uses `u128` for intermediate calculations
   - `saturating_sub()` prevents underflow

4. **Time Validation**:
   - Checks current time via `Clock::get()`

### ⚠️ Potential Issues & Improvements

1. **Current Limitation**:
   ```rust
   require!(
     vesting_account.end_time <= now,
     VestingError::TimePending
   );
   ```
   **Issue**: Beneficiary can only claim after vesting period is completely over  
   **Fix**: Change to `start_time <= now` to enable progressive claiming

2. **No Cancellation Mechanism**:
   - Admin cannot revoke or modify vesting schedules once created
   - Consider adding an `admin_revoke()` instruction

3. **Single Vault**:
   - All vesting accounts share one vault
   - Risk of insufficient funds if over-allocated
   - Consider adding allocation tracking

4. **No Emergency Pause**:
   - No way to halt claims in case of emergency
   - Consider adding pausable functionality

### Recommended Fixes

```rust
// In claim_tokens.rs, replace:
require!(
  vesting_account.end_time <= now,
  VestingError::TimePending
);

// With:
require!(
  vesting_account.start_time <= now,
  VestingError::VestingNotStarted
);
```

## 🚀 Deployment

```bash
# Build
anchor build

# Get program ID
solana address -k target/deploy/tokens_vesting-keypair.json

# Update Anchor.toml and lib.rs with program ID

# Deploy to devnet
anchor deploy --provider.cluster devnet

# Deploy to mainnet
anchor deploy --provider.cluster mainnet
```

## 📚 Additional Resources

- [Anchor Documentation](https://www.anchor-lang.com/)
- [Solana Cookbook](https://solanacookbook.com/)
- [PDA Deep Dive](https://solanacookbook.com/core-concepts/pdas.html)

## 🧠 Key Takeaways

> **Admin creates vesting. Admin funds vault. Users only claim.**

- ✅ Vesting is a **promise from DAO → contributor**
- ✅ Users **never create** their own vesting accounts
- ✅ Linear vesting: unlocked tokens = `(total * elapsed) / duration`
- ✅ Vault is a **program-controlled PDA** (no private keys)
- ✅ Each claim updates `claimed_amount` to prevent double-claiming

---

**License**: MIT