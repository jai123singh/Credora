import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CredoraWallet } from "../target/types/credora_wallet";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
} from "@solana/spl-token";
import { expect } from "chai";
import * as crypto from "crypto";

describe("credora", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Credora as Program<Credora>;

  let usdcMint: PublicKey;
  let statePda: PublicKey;
  let defaulterListPda: PublicKey;
  let whitelistProtocolsPda: PublicKey;
  let backendPubkey: PublicKey;
  let demoLendingProtocol: PublicKey;
  let userKeypair: Keypair;
  let credoraWalletPda: PublicKey;
  let uniquenessPda: PublicKey;
  let sha256Hash: Buffer;

  before(async () => {
    // Create USDC mint
    usdcMint = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      null,
      6
    );

    // Derive PDAs
    [statePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("state")],
      program.programId
    );

    [defaulterListPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("defaulter_list")],
      program.programId
    );

    [whitelistProtocolsPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("whitelist_protocols")],
      program.programId
    );

    // Mock addresses
    backendPubkey = Keypair.generate().publicKey;
    demoLendingProtocol = Keypair.generate().publicKey;

    // Create user keypair
    userKeypair = Keypair.generate();

    // Airdrop SOL to user
    const signature = await provider.connection.requestAirdrop(
      userKeypair.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(signature);

    // Generate SHA256 hash for uniqueness PDA
    const uniqueData =
      userKeypair.publicKey.toBuffer().toString("hex") + Date.now().toString();
    sha256Hash = Buffer.from(
      crypto.createHash("sha256").update(uniqueData).digest()
    );

    [uniquenessPda] = PublicKey.findProgramAddressSync(
      [sha256Hash],
      program.programId
    );

    [credoraWalletPda] = PublicKey.findProgramAddressSync(
      [userKeypair.publicKey.toBuffer(), Buffer.from("credora_wallet")],
      program.programId
    );
  });

  it("Initializes the Credora program", async () => {
    await program.methods
      .initialise(backendPubkey, demoLendingProtocol)
      .accounts({
        payer: provider.wallet.publicKey,
        state: statePda,
        defaulterList: defaulterListPda,
        whitelistProtocols: whitelistProtocolsPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const state = await program.account.state.fetch(statePda);

    expect(state.isInitialized).to.be.true;
    expect(state.publicKeyOfTheBackend.toString()).to.equal(
      backendPubkey.toString()
    );
  });

  it("Creates a Credora wallet for user", async () => {
    const credoraWalletUsdcAta = await anchor.utils.token.associatedAddress({
      mint: usdcMint,
      owner: credoraWalletPda,
    });

    await program.methods
      .createCredoraWalletOfUser(Array.from(sha256Hash))
      .accounts({
        payer: provider.wallet.publicKey,
        user: userKeypair.publicKey,
        uniquenessPda: uniquenessPda,
        credoraWallet: credoraWalletPda,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        usdcMint: usdcMint,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const credoraWallet = await program.account.credoraWallet.fetch(
      credoraWalletPda
    );

    expect(credoraWallet.creditScore.toNumber()).to.equal(50);
    expect(credoraWallet.isDefaulter).to.be.false;
    expect(credoraWallet.authority.toString()).to.equal(
      userKeypair.publicKey.toString()
    );
  });

  it("Sends SOL from Credora wallet", async () => {
    // Transfer SOL to Credora wallet first
    const transferIx = SystemProgram.transfer({
      fromPubkey: provider.wallet.publicKey,
      toPubkey: credoraWalletPda,
      lamports: 0.5 * anchor.web3.LAMPORTS_PER_SOL,
    });

    const tx = new anchor.web3.Transaction().add(transferIx);
    await provider.sendAndConfirm(tx);

    const credoraWalletUsdcAta = await anchor.utils.token.associatedAddress({
      mint: usdcMint,
      owner: credoraWalletPda,
    });

    const recipient = Keypair.generate().publicKey;
    const lamportsToSend = 0.1 * anchor.web3.LAMPORTS_PER_SOL;

    await program.methods
      .sendSol(new anchor.BN(lamportsToSend))
      .accounts({
        user: userKeypair.publicKey,
        credoraWallet: credoraWalletPda,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        recipient: recipient,
        systemProgram: SystemProgram.programId,
      })
      .signers([userKeypair])
      .rpc();

    const recipientBalance = await provider.connection.getBalance(recipient);
    expect(recipientBalance).to.equal(lamportsToSend);
  });

  it("Sends USDC from Credora wallet", async () => {
    const credoraWalletUsdcAta = await anchor.utils.token.associatedAddress({
      mint: usdcMint,
      owner: credoraWalletPda,
    });

    // Mint USDC to Credora wallet
    await mintTo(
      provider.connection,
      provider.wallet.payer,
      usdcMint,
      credoraWalletUsdcAta,
      provider.wallet.publicKey,
      100_000_000 // 100 USDC
    );

    // Create recipient ATA
    const recipientKeypair = Keypair.generate();
    const recipientAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      provider.wallet.payer,
      usdcMint,
      recipientKeypair.publicKey
    );

    const usdcToSend = 50_000_000; // 50 USDC

    await program.methods
      .sendUsdc(new anchor.BN(usdcToSend))
      .accounts({
        user: userKeypair.publicKey,
        credoraWallet: credoraWalletPda,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        recipientUsdcAta: recipientAta.address,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([userKeypair])
      .rpc();

    const recipientBalance = await provider.connection.getTokenAccountBalance(
      recipientAta.address
    );
    expect(recipientBalance.value.amount).to.equal(usdcToSend.toString());
  });
});
