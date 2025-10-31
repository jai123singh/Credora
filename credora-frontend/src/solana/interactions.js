import { Connection, PublicKey, SystemProgram, LAMPORTS_PER_SOL } from '@solana/web3.js';
import { Program, AnchorProvider, BN } from '@coral-xyz/anchor';
import { TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, getAssociatedTokenAddress } from '@solana/spl-token';
import credoraIdl from '../idl/credora.json';
import demoLendingIdl from '../idl/demo_lending_protocol.json';

// Constants
const CREDORA_PROGRAM_ID = new PublicKey('7Aafjt83JfsPvRXAZdBtDjwaoPAJtoUnr18Ug4QMzYH3');
const DEMO_LENDING_PROGRAM_ID = new PublicKey('BVcbjhBfFcAzc6xzjx7SxETWa1QK8NVZ6sar5YkXBusF');
const USDC_MINT = new PublicKey('4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU');
const DEVNET_RPC = 'https://api.devnet.solana.com';

// Global state
let globalData = null;

// Helper function to get connection
const getConnection = () => {
  return new Connection(DEVNET_RPC, 'confirmed');
};

// Helper function to get provider
const getProvider = (wallet) => {
  const connection = getConnection();
  return new AnchorProvider(connection, wallet, { commitment: 'confirmed' });
};

// Helper function to derive PDA
const deriveCredoraWalletPDA = (userPublicKey) => {
  const [pda] = PublicKey.findProgramAddressSync(
    [userPublicKey.toBuffer(), Buffer.from('credora_wallet')],
    CREDORA_PROGRAM_ID
  );
  return pda;
};

// Helper function to derive uniqueness PDA
const deriveUniquenessPDA = (sha256Hash) => {
  const [pda] = PublicKey.findProgramAddressSync(
    [Buffer.from('uniqueness'), Buffer.from(sha256Hash)],
    CREDORA_PROGRAM_ID
  );
  return pda;
};

// Helper function to derive collateralised loan PDA
const deriveCollateralisedLoanPDA = (credoraWallet, count) => {
  const countBuffer = Buffer.alloc(8);
  countBuffer.writeBigUInt64LE(BigInt(count));
  const [pda] = PublicKey.findProgramAddressSync(
    [credoraWallet.toBuffer(), Buffer.from('collateralised_loan'), countBuffer],
    CREDORA_PROGRAM_ID
  );
  return pda;
};

// Helper function to derive uncollateralised loan PDA
const deriveUncollateralisedLoanPDA = (credoraWallet, count) => {
  const countBuffer = Buffer.alloc(8);
  countBuffer.writeBigUInt64LE(BigInt(count));
  const [pda] = PublicKey.findProgramAddressSync(
    [credoraWallet.toBuffer(), Buffer.from('uncollateralised_loan'), countBuffer],
    CREDORA_PROGRAM_ID
  );
  return pda;
};

// Helper function to derive protocol state PDA
const deriveProtocolStatePDA = () => {
  const [pda] = PublicKey.findProgramAddressSync(
    [Buffer.from('protocol_state')],
    DEMO_LENDING_PROGRAM_ID
  );
  return pda;
};

// Helper function to derive whitelist PDA
const deriveWhitelistPDA = () => {
  const [pda] = PublicKey.findProgramAddressSync(
    [Buffer.from('whitelist')],
    CREDORA_PROGRAM_ID
  );
  return pda;
};

// Helper function to derive defaulter list PDA
const deriveDefaulterListPDA = () => {
  const [pda] = PublicKey.findProgramAddressSync(
    [Buffer.from('defaulter_list')],
    CREDORA_PROGRAM_ID
  );
  return pda;
};

// Helper function to convert lamports to SOL with precision
const lamportsToSol = (lamports) => {
  return (lamports / LAMPORTS_PER_SOL).toFixed(9);
};

// Helper function to convert smallest unit to USDC with precision
const smallestUnitToUsdc = (amount) => {
  return (amount / 1000000).toFixed(6);
};

// Helper function to convert USDC to smallest unit
const usdcToSmallestUnit = (usdc) => {
  return Math.floor(usdc * 1000000);
};

// Helper function to convert SOL to lamports
const solToLamports = (sol) => {
  return Math.floor(sol * LAMPORTS_PER_SOL);
};

// Helper function to convert percentage
const convertPercentage = (value) => {
  return (value / 100).toFixed(2);
};

// Helper function to convert timestamp to date
const timestampToDate = (timestamp) => {
  return new Date(timestamp * 1000).toLocaleString();
};

// 1. Function to fetch latest data
export const fetchLatestData = async (wallet) => {
  try {
    if (!wallet || !wallet.publicKey) {
      globalData = null;
      return null;
    }

    const connection = getConnection();
    const userPublicKey = wallet.publicKey;
    
    // Derive Credora wallet PDA
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    
    // Check if Credora wallet exists
    const credoraWalletAccount = await connection.getAccountInfo(credoraWalletPDA);
    
    if (!credoraWalletAccount) {
      globalData = { credoraWalletExists: false };
      return globalData;
    }

    // Initialize provider and program
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    const lendingProgram = new Program(demoLendingIdl, DEMO_LENDING_PROGRAM_ID, provider);

    // Fetch Credora wallet data
    const credoraWalletData = await credoraProgram.account.credoraWallet.fetch(credoraWalletPDA);
    
    // Get USDC ATA address
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(
      USDC_MINT,
      credoraWalletPDA,
      true
    );

    // Get SOL balance
    const solBalance = await connection.getBalance(credoraWalletPDA);
    
    // Get USDC balance
    let usdcBalance = 0;
    try {
      const usdcAccount = await connection.getTokenAccountBalance(credoraWalletUsdcAta);
      usdcBalance = parseInt(usdcAccount.value.amount);
    } catch (e) {
      usdcBalance = 0;
    }

    // Fetch collateralised loans
    const collateralisedLoans = [];
    const totalCollateralisedLoans = credoraWalletData.totalNumberOfCollateralisedLoans.toNumber();
    
    for (let i = 0; i < totalCollateralisedLoans; i++) {
      try {
        const loanPDA = deriveCollateralisedLoanPDA(credoraWalletPDA, i);
        const loanData = await credoraProgram.account.collateralisedLoanDetails.fetch(loanPDA);
        collateralisedLoans.push({
          count: i,
          pda: loanPDA.toString(),
          loanAmount: smallestUnitToUsdc(loanData.loanAmountInUsdc.toNumber()),
          interestRate: convertPercentage(loanData.interestRate.toNumber()),
          startingTime: timestampToDate(loanData.startingTimeOfLoan.toNumber()),
          startingTimeRaw: loanData.startingTimeOfLoan.toNumber(),
          isActive: loanData.isLoanActive,
          lendingProtocol: loanData.lendingProtocolAddress.toString(),
          collateralPercentage: convertPercentage(loanData.collateralRequirementPercentage),
          protocolUsdcAta: loanData.usdcAtaAccountOfLendingProtocol.toString()
        });
      } catch (e) {
        console.error(`Error fetching collateralised loan ${i}:`, e);
      }
    }

    // Fetch uncollateralised loans
    const uncollateralisedLoans = [];
    const totalUncollateralisedLoans = credoraWalletData.totalNumberOfUncollateralisedLoans.toNumber();
    
    for (let i = 0; i < totalUncollateralisedLoans; i++) {
      try {
        const loanPDA = deriveUncollateralisedLoanPDA(credoraWalletPDA, i);
        const loanData = await credoraProgram.account.uncollateralisedLoanDetails.fetch(loanPDA);
        uncollateralisedLoans.push({
          count: i,
          pda: loanPDA.toString(),
          loanAmount: smallestUnitToUsdc(loanData.loanAmountInUsdc.toNumber()),
          interestRate: convertPercentage(loanData.interestRate.toNumber()),
          startingTime: timestampToDate(loanData.startingTimeOfLoan.toNumber()),
          startingTimeRaw: loanData.startingTimeOfLoan.toNumber(),
          isActive: loanData.isLoanActive,
          lendingProtocol: loanData.lendingProtocolAddress.toString(),
          lastRepaymentDate: timestampToDate(loanData.lastTimestampBeforeWhichLoanHasToBePayedBack.toNumber()),
          lastRepaymentDateRaw: loanData.lastTimestampBeforeWhichLoanHasToBePayedBack.toNumber(),
          protocolUsdcAta: loanData.usdcAtaAccountOfLendingProtocol.toString(),
          isDefaulted: loanData.isLoanDefaulted
        });
      } catch (e) {
        console.error(`Error fetching uncollateralised loan ${i}:`, e);
      }
    }

    // Fetch protocol state (for interest rate)
    let protocolInterestRate = '0.00';
    try {
      const protocolStatePDA = deriveProtocolStatePDA();
      const protocolStateData = await lendingProgram.account.protocolState.fetch(protocolStatePDA);
      protocolInterestRate = convertPercentage(protocolStateData.annualInterestRateOnCollateralisedLoan);
    } catch (e) {
      console.error('Error fetching protocol state:', e);
    }

    // Fetch whitelist
    let whitelistAddresses = [];
    try {
      const whitelistPDA = deriveWhitelistPDA();
      const whitelistData = await credoraProgram.account.whitelistProtocols.fetch(whitelistPDA);
      whitelistAddresses = whitelistData.protocols.map(p => p.toString());
    } catch (e) {
      console.error('Error fetching whitelist:', e);
    }
    
    // Add Demo Lending Protocol as fallback if whitelist is empty or not fetched
    if (whitelistAddresses.length === 0) {
      whitelistAddresses = [DEMO_LENDING_PROGRAM_ID.toString()];
    }

    // Fetch defaulter list
    let defaulterAddresses = [];
    try {
      const defaulterListPDA = deriveDefaulterListPDA();
      const defaulterListData = await credoraProgram.account.defaulterList.fetch(defaulterListPDA);
      defaulterAddresses = defaulterListData.defaulters.map(d => d.toString());
    } catch (e) {
      console.error('Error fetching defaulter list:', e);
    }

    // Compile all data
    globalData = {
      credoraWalletExists: true,
      credoraWalletAddress: credoraWalletPDA.toString(),
      credoraWalletUsdcAta: credoraWalletUsdcAta.toString(),
      solBalance: lamportsToSol(solBalance),
      usdcBalance: smallestUnitToUsdc(usdcBalance),
      creditScore: credoraWalletData.creditScore.toNumber(),
      uniquenessPda: credoraWalletData.uniquenessPda.toString(),
      isDefaulter: credoraWalletData.isDefaulter,
      uncollateralisedLoanMaxLimit: smallestUnitToUsdc(credoraWalletData.uncollateralisedLoanMaxLimit.toNumber()),
      remainingUncollateralisedLoanLimit: smallestUnitToUsdc(credoraWalletData.remainingUncollateralisedLoanLimit.toNumber()),
      interestRateOnUncollateralisedLoan: convertPercentage(credoraWalletData.interestRateOnUncollateralisedLoan.toNumber()),
      collateralisedLoans,
      uncollateralisedLoans,
      protocolInterestRate,
      whitelistAddresses,
      defaulterAddresses
    };

    return globalData;
  } catch (error) {
    console.error('Error fetching latest data:', error);
    throw error;
  }
};

// 2. Function to send SOL
export const sendSol = async (wallet, recipientAddress, numberOfLamports) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);
    const recipient = new PublicKey(recipientAddress);

    const tx = await credoraProgram.methods
      .sendSol(new BN(numberOfLamports))
      .accounts({
        user: userPublicKey,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        recipient: recipient,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error sending SOL:', error);
    throw error;
  }
};

// 3. Function to send USDC
export const sendUsdc = async (wallet, recipientUsdcAtaAddress, usdcAmtToBeSent) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);
    const recipientUsdcAta = new PublicKey(recipientUsdcAtaAddress);

    const tx = await credoraProgram.methods
      .sendUsdc(new BN(usdcAmtToBeSent))
      .accounts({
        user: userPublicKey,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        recipientUsdcAta: recipientUsdcAta,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error sending USDC:', error);
    throw error;
  }
};

// 4. Function to take collateralised loan
export const takeCollateralisedLoan = async (wallet, amountOfUsdcLoanRequired, lendingProtocolAddress) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    const lendingProgram = new Program(demoLendingIdl, DEMO_LENDING_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);
    
    // Fetch current loan count
    const credoraWalletData = await credoraProgram.account.credoraWallet.fetch(credoraWalletPDA);
    const loanCount = credoraWalletData.totalNumberOfCollateralisedLoans.toNumber();
    
    const collateralisedLoanDetailsPDA = deriveCollateralisedLoanPDA(credoraWalletPDA, loanCount);
    const whitelistPDA = deriveWhitelistPDA();
    const lendingProtocol = new PublicKey(lendingProtocolAddress);
    const protocolStatePDA = deriveProtocolStatePDA();
    
    // Get protocol USDC account
    const protocolStateData = await lendingProgram.account.protocolState.fetch(protocolStatePDA);
    const programUsdcAccount = protocolStateData.programUsdcAccount;

    const tx = await credoraProgram.methods
      .takeCollateralisedLoan(new BN(amountOfUsdcLoanRequired))
      .accounts({
        user: userPublicKey,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        collateralisedLoanDetails: collateralisedLoanDetailsPDA,
        whitelistProtocols: whitelistPDA,
        lendingProtocol: lendingProtocol,
        protocolState: protocolStatePDA,
        programUsdcAccount: programUsdcAccount,
        credoraProgram: CREDORA_PROGRAM_ID,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error taking collateralised loan:', error);
    throw error;
  }
};

// 5. Function to take uncollateralised loan
export const takeUncollateralisedLoan = async (wallet, amountOfUsdcLoanRequired, amountOfTimeInSeconds, lendingProtocolAddress) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    const lendingProgram = new Program(demoLendingIdl, DEMO_LENDING_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);
    
    // Fetch current loan count
    const credoraWalletData = await credoraProgram.account.credoraWallet.fetch(credoraWalletPDA);
    const loanCount = credoraWalletData.totalNumberOfUncollateralisedLoans.toNumber();
    
    const uncollateralisedLoanDetailsPDA = deriveUncollateralisedLoanPDA(credoraWalletPDA, loanCount);
    const whitelistPDA = deriveWhitelistPDA();
    const lendingProtocol = new PublicKey(lendingProtocolAddress);
    const protocolStatePDA = deriveProtocolStatePDA();
    
    // Get protocol USDC account
    const protocolStateData = await lendingProgram.account.protocolState.fetch(protocolStatePDA);
    const programUsdcAccount = protocolStateData.programUsdcAccount;

    const tx = await credoraProgram.methods
      .takeUncollateralisedLoan(new BN(amountOfUsdcLoanRequired), new BN(amountOfTimeInSeconds))
      .accounts({
        user: userPublicKey,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        uncollateralisedLoanDetails: uncollateralisedLoanDetailsPDA,
        whitelistProtocols: whitelistPDA,
        lendingProtocol: lendingProtocol,
        protocolState: protocolStatePDA,
        programUsdcAccount: programUsdcAccount,
        credoraProgram: CREDORA_PROGRAM_ID,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error taking uncollateralised loan:', error);
    throw error;
  }
};

// 6. Function to payback collateralised loan
export const paybackCollateralisedLoan = async (wallet, loanCount) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);
    
    const collateralisedLoanDetailsPDA = deriveCollateralisedLoanPDA(credoraWalletPDA, loanCount);
    
    // Fetch loan details to get protocol USDC ATA
    const loanData = await credoraProgram.account.collateralisedLoanDetails.fetch(collateralisedLoanDetailsPDA);
    const protocolUsdcAta = loanData.usdcAtaAccountOfLendingProtocol;
    const protocolStatePDA = deriveProtocolStatePDA();

    const tx = await credoraProgram.methods
      .repayCollateralisedLoan(new BN(loanCount))
      .accounts({
        user: userPublicKey,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        collateralisedLoanDetails: collateralisedLoanDetailsPDA,
        protocolState: protocolStatePDA,
        protocolUsdcAta: protocolUsdcAta,
        credoraProgram: CREDORA_PROGRAM_ID,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error repaying collateralised loan:', error);
    throw error;
  }
};

// 7. Function to payback uncollateralised loan
export const paybackUncollateralisedLoan = async (wallet, loanCount) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);
    
    const uncollateralisedLoanDetailsPDA = deriveUncollateralisedLoanPDA(credoraWalletPDA, loanCount);
    
    // Fetch loan details to get protocol USDC ATA
    const loanData = await credoraProgram.account.uncollateralisedLoanDetails.fetch(uncollateralisedLoanDetailsPDA);
    const protocolUsdcAta = loanData.usdcAtaAccountOfLendingProtocol;

    const tx = await credoraProgram.methods
      .repayUncollateralisedLoan(new BN(loanCount))
      .accounts({
        user: userPublicKey,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        uncollateralisedLoanDetails: uncollateralisedLoanDetailsPDA,
        protocolUsdcAta: protocolUsdcAta,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error repaying uncollateralised loan:', error);
    throw error;
  }
};

// 8. Function to create Credora wallet for user
export const createCredoraWalletForUser = async (wallet, phoneNumber) => {
  try {
    const provider = getProvider(wallet);
    const credoraProgram = new Program(credoraIdl, CREDORA_PROGRAM_ID, provider);
    
    const userPublicKey = wallet.publicKey;
    
    // Generate SHA256 hash of phone number
    const encoder = new TextEncoder();
    const data = encoder.encode(phoneNumber);
    const hashBuffer = await crypto.subtle.digest('SHA-256', data);
    const sha256Hash = Array.from(new Uint8Array(hashBuffer));
    
    const uniquenessPDA = deriveUniquenessPDA(sha256Hash);
    const credoraWalletPDA = deriveCredoraWalletPDA(userPublicKey);
    const credoraWalletUsdcAta = await getAssociatedTokenAddress(USDC_MINT, credoraWalletPDA, true);

    const tx = await credoraProgram.methods
      .createCredoraWalletOfUser(sha256Hash)
      .accounts({
        payer: userPublicKey,
        user: userPublicKey,
        uniquenessPda: uniquenessPDA,
        credoraWallet: credoraWalletPDA,
        credoraWalletUsdcAta: credoraWalletUsdcAta,
        usdcMint: USDC_MINT,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await provider.connection.confirmTransaction(tx, 'confirmed');
    
    // Refresh data
    await fetchLatestData(wallet);
    
    return { success: true, signature: tx };
  } catch (error) {
    console.error('Error creating Credora wallet:', error);
    throw error;
  }
};

// Export helper to get current global data
export const getGlobalData = () => globalData;

// Export helper functions
export {
  lamportsToSol,
  smallestUnitToUsdc,
  usdcToSmallestUnit,
  solToLamports,
  convertPercentage,
  timestampToDate
};
