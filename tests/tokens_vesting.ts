import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TokensVesting } from "../target/types/tokens_vesting";
import { PublicKey } from "@solana/web3.js";

describe("tokens_vesting", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.tokensVesting as Program<TokensVesting>;
  
  const admin = provider.wallet; 

  const user = anchor.web3.Keypair.generate();

  const [vesting_seeds] = PublicKey.findProgramAddressSync([Buffer.from("vesting_account"), user.publicKey.toBuffer()],program.programId);

  const [config] = PublicKey.findProgramAddressSync([Buffer.from("config")], program.programId);


  it("Is initialized!", async () => {
    // Add your test here.
    const tx = program.methods.initialize;
    console.log("Your transaction signature", tx);
  });

  it("initialized vesting account", async () => {

    const tx = program.methods.initializeVestingAccount(
      new anchor.BN(1770557935),
      new anchor.BN(2770557935),
      new anchor.BN(3_000_000_000)
    ).accounts({
      beneficiary: user.publicKey,
      admin: admin.publicKey,
      config,
  })
    console.log("Your transaction signature", tx);
  })

  it("claim tokens", async () => {
    const tx = program.methods.claimTokens().accounts({
      beneficiary: user.publicKey,
      admin: admin.publicKey,
      config,
      vestingAccount: vesting_seeds,
    });
    console.log("Your transaction signature", tx);
  })


});
