import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DemoLendingProtocol } from "../target/types/demo_lending_protocol";
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DemoLendingProtocol } from "../target/types/demo_lending_protocol";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { 
  TOKEN_PROGRAM_ID, 
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
} from "@solana/spl-token";
import { expect } from "chai";

describe("demo_lending_protocol", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.DemoLendingProtocol as Program<DemoLendingProtocol>;
  
  let usdcMint: PublicKey;
  let protocolStatePda: PublicKey;
  let programUsdcAccount: PublicKey;
  let credoraProgramAddress: PublicKey;

  before(async () => {
    // Create USDC mint
    usdcMint = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      null,
      6
    );

    // Derive protocol state PDA
    [protocolStatePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("protocol_state")],
      program.programId
    );

    // Derive program USDC account
    programUsdcAccount = await anchor.utils.token.associatedAddress({
      mint: usdcMint,
      owner: protocolStatePda,
    });

    // Mock Credora program address
    credoraProgramAddress = Keypair.generate().publicKey;
  });

  it("Initializes the lending protocol", async () => {
    await program.methods
      .initialize(credoraProgramAddress)
      .accounts({
        protocolState: protocolStatePda,
        programUsdcAccount: programUsdcAccount,
        usdcMint: usdcMint,
        authority: provider.wallet.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const protocolState = await program.account.protocolState.fetch(protocolStatePda);
    
    expect(protocolState.isInitialized).to.be.true;
    expect(protocolState.annualInterestRateOnCollateralisedLoan).to.equal(8);
    expect(protocolState.collateralRequirementPercentage).to.equal(200);
  });

  it("Issues a collateralised loan", async () => {
    // Mint USDC to program account
    await mintTo(
      provider.connection,
      provider.wallet.payer,
      usdcMint,
      programUsdcAccount,
      provider.wallet.publicKey,
      1000_000_000 // 1000 USDC
    );

    // Create PDA ATA for receiving loan
    const pdaKeypair = Keypair.generate();
    const pdaAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      provider.wallet.payer,
      usdcMint,
      pdaKeypair.publicKey
    );

    const solDeposited = 5_000_000_000; // 5 SOL

    await program.methods
      .getCollateralisedLoan(new anchor.BN(solDeposited))
      .accounts({
        protocolState: protocolStatePda,
        programUsdcAccount: programUsdcAccount,
        pdaAtaAccount: pdaAta.address,
        credoraProgram: credoraProgramAddress,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const pdaAtaBalance = await provider.connection.getTokenAccountBalance(pdaAta.address);
    
    // 5 SOL * 2 / 10 = 1 USDC, then / 2 for 50% LTV = 0.5 USDC
    expect(Number(pdaAtaBalance.value.amount)).to.be.greaterThan(0);
  });

  it("Issues an uncollateralised loan", async () => {
    const pdaKeypair = Keypair.generate();
    const pdaAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      provider.wallet.payer,
      usdcMint,
      pdaKeypair.publicKey
    );

    const loanAmount = 50_000_000; // 50 USDC

    await program.methods
      .getUncollateralisedLoan(new anchor.BN(loanAmount))
      .accounts({
        protocolState: protocolStatePda,
        programUsdcAccount: programUsdcAccount,
        pdaAtaAccount: pdaAta.address,
        credoraProgram: credoraProgramAddress,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const pdaAtaBalance = await provider.connection.getTokenAccountBalance(pdaAta.address);
    expect(pdaAtaBalance.value.amount).to.equal(loanAmount.toString());
  });
});