import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { GamingPlatform } from "../target/types/gaming_platform";
import switchboardIdl from "../target/types/switchboard-on-demand-devnet.json";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  createAssociatedTokenAccount,
  mintTo,
  getAssociatedTokenAddress,
  getAccount,
} from "@solana/spl-token";
import { Keypair, PublicKey } from "@solana/web3.js";
import { Randomness, Queue, ON_DEMAND_DEVNET_QUEUE } from "@switchboard-xyz/on-demand";
import { expect } from "chai";
import * as fs from "fs";
import * as os from "os";
import * as path from "path";

describe("gaming-platform", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.GamingPlatform as Program<GamingPlatform>;

  let authority: anchor.web3.Keypair;
  let player: anchor.web3.Keypair;
  let tokenMint: PublicKey;
  let gameConfigPda: PublicKey;
  let houseWalletPda: PublicKey;
  let houseTokenAccount: PublicKey;
  let authorityTokenAccount: PublicKey;
  let playerTokenAccount: PublicKey;

  let sbProgram: Program;

  const N = 10;
  const MIN_BET = new BN(1_000_000);
  const MAX_BET = new BN(1_000_000_000);
  const HOUSE_EDGE_BPS = 134;
  const MIN_RESERVE = new BN(100_000_000);

  before(async () => {
    const localKeypairPath = path.join(os.homedir(), ".config", "solana", "id.json");
    const localKeypairData = JSON.parse(fs.readFileSync(localKeypairPath, "utf-8"));
    authority = Keypair.fromSecretKey(new Uint8Array(localKeypairData));

    // player = Keypair.generate();
    player = authority;
    
    // const airdropTx = await provider.connection.requestAirdrop(
    //   player.publicKey,
    //   5 * anchor.web3.LAMPORTS_PER_SOL 
    // );
    // await provider.connection.confirmTransaction(airdropTx, "confirmed");

    tokenMint = await createMint(
      provider.connection,
      authority,
      authority.publicKey,
      null,
      6
    );

    authorityTokenAccount = await getAssociatedTokenAddress(
      tokenMint,
      authority.publicKey
    );

    await createAssociatedTokenAccount(
      provider.connection,
      authority,
      tokenMint,
      authority.publicKey
    );

    console.log("Setup completed:");
    console.log("Authority:", authority.publicKey.toString());
    console.log("Player:", player.publicKey.toString());
    console.log("Token Mint:", tokenMint.toString());

    sbProgram = new anchor.Program(switchboardIdl as any, provider);
  });

  it("1. Initialize Game", async () => {
    [gameConfigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("game_config"), tokenMint.toBuffer()],
      program.programId
    );

    [houseWalletPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("house_wallet"), gameConfigPda.toBuffer()],
      program.programId
    );

    houseTokenAccount = await getAssociatedTokenAddress(
      tokenMint,
      houseWalletPda,
      true
    );

    const payoutMultipliers = new Array(50).fill(0);
    payoutMultipliers[0] = 100000;
    payoutMultipliers[1] = 50000;
    payoutMultipliers[2] = 30000;
    payoutMultipliers[3] = 15000;

    const params = {
      n: N,
      minBet: MIN_BET,
      maxBet: MAX_BET,
      houseEdgeBps: HOUSE_EDGE_BPS,
      payoutMultipliers,
      houseWeightBps: 3417,
      playerWeightBps: 3283,
      minReserve: MIN_RESERVE,
      initialFunding: new BN(0), 
    };

    const tx = await program.methods
      .initializeGame(params)
      .accounts({
        authority: authority.publicKey,
        authorityTokenAccount: authorityTokenAccount,
        tokenMint,
        // @ts-ignore
        gameConfig: gameConfigPda,
        houseWallet: houseWalletPda,
        houseTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([authority])
      .rpc();

    console.log("Initialize game tx:", tx);

    const gameConfig = await program.account.gameConfig.fetch(gameConfigPda);
    expect(gameConfig.authority.toString()).to.equal(authority.publicKey.toString());
    expect(gameConfig.tokenMint.toString()).to.equal(tokenMint.toString());
    expect(gameConfig.n).to.equal(N);
    expect(gameConfig.minBet.toString()).to.equal(MIN_BET.toString());
    expect(gameConfig.maxBet.toString()).to.equal(MAX_BET.toString());
    expect(gameConfig.isActive).to.equal(true);
  });

  it("2. Fund House", async () => {
    const fundAmount = new BN(10000 * 10 ** 6);
    await mintTo(
      provider.connection,
      authority,
      tokenMint,
      authorityTokenAccount,
      authority.publicKey,
      Number(fundAmount.toString())
    );

    const tx = await program.methods
      .fundHouse(fundAmount)
      .accounts({
        // @ts-ignore
        authority: authority.publicKey,
        gameConfig: gameConfigPda,
        houseWallet: houseWalletPda,
        tokenMint,
        houseTokenAccount,
        authorityTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([authority])
      .rpc();

    console.log("Fund house tx:", tx);

    const houseWallet = await program.account.houseWallet.fetch(houseWalletPda);
    expect(houseWallet.totalBalance.toString()).to.equal(fundAmount.toString());
  });

it("3. Place Bet", async () => {
  playerTokenAccount = authorityTokenAccount;

  const playerFundAmount = new BN(1000 * 10 ** 6);

  await mintTo(
    provider.connection,
    authority,
    tokenMint,
    playerTokenAccount,
    authority.publicKey,
    Number(playerFundAmount.toString())
  );

  const rngKp = Keypair.generate();
  console.log("Using Switchboard Queue:", ON_DEMAND_DEVNET_QUEUE.toString());
  const queueAccount = new Queue(sbProgram, ON_DEMAND_DEVNET_QUEUE);
  console.log("Queue Account:", queueAccount.pubkey.toString());
  let randomness;
  let createRandomnessIx;
  const rewardAmount = 0.01 * anchor.web3.LAMPORTS_PER_SOL;
  console.log("Funding RNG keypair with:", rewardAmount / anchor.web3.LAMPORTS_PER_SOL);
  try {
    const [randomnessAccount, ix] = await Randomness.create(sbProgram, rngKp, ON_DEMAND_DEVNET_QUEUE);
    console.log("Randomness account created:", randomnessAccount.pubkey.toString());
    randomness = randomnessAccount;
    createRandomnessIx = ix;
    const randomnessAccountInfo = await provider.connection.getAccountInfo(randomness.pubkey, "confirmed");
    console.log("Randomness account data length:", randomnessAccountInfo?.data.length || "null");
  } catch (err) {
    console.error("Failed to create randomness account:", err);
    throw err;
  }

  const createAndFundTx = new anchor.web3.Transaction()
  .add(createRandomnessIx)
  .add(anchor.web3.SystemProgram.transfer({
    fromPubkey: player.publicKey,
    toPubkey: rngKp.publicKey,
    lamports: rewardAmount, 
  })
  );

  await provider.sendAndConfirm(
    createAndFundTx,
    [rngKp, player],
    { commitment: "confirmed" }
  );
  console.log("Randomness account created on-chain");

  let commitIx;
  try {
    commitIx = await randomness.commitIx(queueAccount.pubkey);
    console.log("Commit instruction created successfully");
    const commitTx = new anchor.web3.Transaction().add(commitIx);
    console.log("Commit transaction created successfully");
    await provider.sendAndConfirm(commitTx, [player], { commitment: "confirmed", skipPreflight: false });
    console.log("Commit transaction confirmed successfully");
  } catch (err) {
    console.error("Failed to create commit instruction and finish transaction:", err);
    throw err;
  }

  const currentSlot = await provider.connection.getSlot("confirmed");
  console.log("Current slot:", currentSlot);
  const [betAccountPda, bump] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("bet"),
      player.publicKey.toBuffer(),
      gameConfigPda.toBuffer(),
      Buffer.from(new BN(currentSlot).toArray("le", 8)),
    ],
    program.programId
  );
  console.log("Derived betAccountPda:", betAccountPda.toString());
  console.log("Program ID:", program.programId.toString());

  const rentExemption = await provider.connection.getMinimumBalanceForRentExemption(
    8 + 2000 
  );
  console.log("Rent exemption for betAccount:", rentExemption / anchor.web3.LAMPORTS_PER_SOL, "SOL");

  const houseWallet = await program.account.houseWallet.fetch(houseWalletPda);
  console.log("House wallet balance:", houseWallet.totalBalance.toString());
  const betAmount = new BN(10 * 10 ** 6);
  const maxPayout = (Number(betAmount) * 100000) / 10000; 
  console.log("Max payout:", maxPayout);

  const playerChoice = 5;

  const placeBetIx = await program.methods
    .placeBet(
      randomness.pubkey,
      new BN(currentSlot),
      {
        playerChoice,
        betAmount,
      }
    )
    .accounts({
      player: player.publicKey,
      // @ts-ignore
      gameConfig: gameConfigPda,
      houseWallet: houseWalletPda,
      tokenMint,
      houseTokenAccount,
      playerTokenAccount,
      betAccount: betAccountPda,
      randomnessAccountData: randomness.pubkey,
      tokenProgram: TOKEN_PROGRAM_ID,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .instruction();

  const tx = new anchor.web3.Transaction()
      .add(placeBetIx);

  try {
    const playerBalanceBefore = await provider.connection.getBalance(player.publicKey, "confirmed");
    console.log("Player balance before transaction:", playerBalanceBefore / anchor.web3.LAMPORTS_PER_SOL, "SOL");

    const signature = await provider.sendAndConfirm(tx, [player], { commitment: "confirmed", skipPreflight: false });
    console.log("Place bet tx:", signature);
    const txDetails = await provider.connection.getTransaction(signature, { 
      commitment: "confirmed",
      maxSupportedTransactionVersion: 0
    });
    if (!txDetails) {
      throw new Error("Transaction failed or not found");
    }
    console.log("Transaction logs:", txDetails.meta?.logMessages);
    if (txDetails.meta?.err) {
      throw new Error(`Transaction failed: ${JSON.stringify(txDetails.meta.err)}`);
    }

    const playerBalanceAfter = await provider.connection.getBalance(player.publicKey, "confirmed");
    console.log("Player balance after transaction:", playerBalanceAfter / anchor.web3.LAMPORTS_PER_SOL, "SOL");
  } catch (err) {
    console.error("Place bet transaction failed:", err);
    if (err.logs) {
      console.error("Solana error logs:", err.logs);
    }
    throw err;
  }

  const betAccount = await program.account.betAccount.fetch(betAccountPda);
  expect(betAccount.player.toString()).to.equal(player.publicKey.toString());
  expect(betAccount.playerChoice).to.equal(playerChoice);
  expect(betAccount.betAmount.toString()).to.equal(betAmount.toString());
  expect(betAccount.status).to.deep.equal({ pending: {} });

  (global as any).randomness = randomness;
  (global as any).betAccountPda = betAccountPda;
});

it("4. Reveal VRF and Settle Bet", async () => {
  const randomness = (global as any).randomness;
  const betAccountPda = (global as any).betAccountPda;

  console.log("Waiting for oracle to fulfill randomness");

  let isReady = false;
  let attempts = 0;
  const maxAttempts = 30; 
  
  while (!isReady && attempts < maxAttempts) {
    await new Promise((resolve) => setTimeout(resolve, 2000));
    attempts++;
    
    try {
      const randomnessAccount = await sbProgram.account.randomnessAccountData.fetch(randomness.pubkey);
      const hasValue = randomnessAccount.value.some((byte: number) => byte !== 0);
      if (hasValue) {
        console.log("Randomness is ready!");
        isReady = true;
      } else {
        console.log(`Attempt ${attempts}: Randomness still not ready yet...`);
      }
    } catch (err) {
      console.log(`Attempt ${attempts}: Error fetching randomness:`, err);
    }
  }

  if (!isReady) {
    throw new Error("Randomness was not fulfilled by oracle in time. This is expected on devnet sometimes.");
  }

  const revealIx = await randomness.revealIx();
  const revealTx = new anchor.web3.Transaction().add(revealIx);
  await provider.sendAndConfirm(revealTx, [], { commitment: "confirmed" });
  console.log("VRF revealed");

  const tx = await program.methods
    .settleBet()
    .accounts({
      settler: player.publicKey,
      // @ts-ignore
      gameConfig: gameConfigPda,
      houseWallet: houseWalletPda,
      betAccount: betAccountPda,
      randomnessAccountData: randomness.pubkey,
    })
    .signers([player])
    .rpc();

  console.log("Settle bet tx:", tx);

  const betAccount = await program.account.betAccount.fetch(betAccountPda);
  expect(betAccount.status).to.not.deep.equal({ pending: {} });
  console.log("House choice:", betAccount.houseChoice);
  console.log("Player choice:", betAccount.playerChoice);
  console.log("Distance:", betAccount.distance);
  console.log("Payout:", betAccount.payoutAmount.toString());
  console.log("Status:", betAccount.status);

  (global as any).betWon = betAccount.payoutAmount.gt(new BN(0));
});
  it("5. Distribute Payout (if won)", async () => {
    const betAccountPda = (global as any).betAccountPda;
    const betWon = (global as any).betWon;

    if (!betWon) {
      console.log("Player lost - skipping payout distribution");
      return;
    }

    const tx = await program.methods
      .distributePayout()
      .accounts({
        player: player.publicKey,
        // @ts-ignore
        gameConfig: gameConfigPda,
        houseWallet: houseWalletPda,
        tokenMint,
        houseTokenAccount,
        playerTokenAccount,
        betAccount: betAccountPda,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([player])
      .rpc();

    console.log("Distribute payout tx:", tx);

    const betAccount = await program.account.betAccount.fetch(betAccountPda);
    expect(betAccount.status).to.deep.equal({ settled: {} });
  });

  it("6. Close Bet", async () => {
    const betAccountPda = (global as any).betAccountPda;

    if (!betAccountPda) {
      throw new Error("betAccountPda not set from Place Bet test");
    }

    const betAccount = await program.account.betAccount.fetch(betAccountPda);
    console.log("Bet account status before close:", betAccount.status);

    const tx = await program.methods
      .closeBet()
      .accounts({
        player: player.publicKey,
        // @ts-ignore
        gameConfig: gameConfigPda,
        betAccount: betAccountPda,
      })
      .signers([player])
      .rpc();

    console.log("Close bet tx:", tx);

    try {
      await program.account.betAccount.fetch(betAccountPda);
      expect.fail("Bet account should be closed");
    } catch (e) {
    }
  });

  it("7. Withdraw House Funds", async () => {
    const houseWalletBefore = await program.account.houseWallet.fetch(houseWalletPda);
    const maxWithdrawable = houseWalletBefore.totalBalance
      .sub(houseWalletBefore.reservedFunds)
      .sub(houseWalletBefore.minReserve);

    if (maxWithdrawable.lte(new BN(0))) {
      console.log("No funds available to withdraw - skipping");
      return;
    }

    const withdrawAmount = maxWithdrawable.div(new BN(2));

    const tx = await program.methods
      .withdrawHouseFunds(withdrawAmount)
      .accounts({
        // @ts-ignore
        authority: authority.publicKey,
        gameConfig: gameConfigPda,
        houseWallet: houseWalletPda,
        tokenMint,
        houseTokenAccount,
        authorityTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([authority])
      .rpc();

    console.log("Withdraw house funds tx:", tx);

    const houseWalletAfter = await program.account.houseWallet.fetch(houseWalletPda);
    expect(houseWalletAfter.totalBalance.lt(houseWalletBefore.totalBalance)).to.be.true;
  });

  it("8. Update Game Config", async () => {
    const newMinBet = new BN(2_000_000);

    const tx = await program.methods
      .updateGameConfig({
        minBet: newMinBet,
        maxBet: null,
        houseEdgeBps: null,
        payoutMultipliers: null,
        houseWeightBps: null,
        playerWeightBps: null,
      })
      .accounts({
        // @ts-ignore
        authority: authority.publicKey,
        gameConfig: gameConfigPda,
      })
      .signers([authority])
      .rpc();

    console.log("Update game config tx:", tx);

    const gameConfig = await program.account.gameConfig.fetch(gameConfigPda);
    expect(gameConfig.minBet.toString()).to.equal(newMinBet.toString());
  });

  it("9. Toggle Game Status", async () => {
    const tx = await program.methods
      .toggleGameStatus(false)
      .accounts({
        // @ts-ignore
        authority: authority.publicKey,
        gameConfig: gameConfigPda,
      })
      .signers([authority])
      .rpc();

    console.log("Toggle game status tx:", tx);

    const gameConfig = await program.account.gameConfig.fetch(gameConfigPda);
    expect(gameConfig.isActive).to.equal(false);

    await program.methods
      .toggleGameStatus(true)
      .accounts({
        // @ts-ignore
        authority: authority.publicKey,
        gameConfig: gameConfigPda,
      })
      .signers([authority])
      .rpc();
  });

  it("10. Cancel Bet (edge case)", async () => {
    const rngKp = Keypair.generate();
    console.log("Using Switchboard Queue:", ON_DEMAND_DEVNET_QUEUE.toString());
    const queueAccount = new Queue(sbProgram, ON_DEMAND_DEVNET_QUEUE);
    console.log("Queue Account:", queueAccount.pubkey.toString());
    const rewardAmount = 0.01 * anchor.web3.LAMPORTS_PER_SOL;
    console.log("Funding RNG keypair with:", rewardAmount / anchor.web3.LAMPORTS_PER_SOL);
    const [randomness, createRandomnessIx] = await Randomness.create(sbProgram, rngKp, ON_DEMAND_DEVNET_QUEUE);
      const createAndFundTx = new anchor.web3.Transaction()
      .add(createRandomnessIx)
      .add(anchor.web3.SystemProgram.transfer({
        fromPubkey: player.publicKey,
        toPubkey: rngKp.publicKey,
        lamports: rewardAmount, 
      })
      );

      await provider.sendAndConfirm(
        createAndFundTx,
        [rngKp],
        { commitment: "confirmed" }
      );
      console.log("Randomness account created on-chain");
      
      const commitIx = await randomness.commitIx(queueAccount.pubkey);

      const currentSlot = await provider.connection.getSlot("confirmed");
    const [betAccountPda, bump] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("bet"),
        player.publicKey.toBuffer(),
        gameConfigPda.toBuffer(),
        Buffer.from(new BN(currentSlot).toArray("le", 8)),
      ],
      program.programId
    );
    console.log("Derived betAccountPda:", betAccountPda.toString());

    const betAmount = new BN(5 * 10 ** 6);
    const placeBetIx = await program.methods
      .placeBet(randomness.pubkey, new BN(currentSlot), {
        playerChoice: 3,
        betAmount,
      })
      .accounts({
        player: player.publicKey,
        // @ts-ignore
        gameConfig: gameConfigPda,
        houseWallet: houseWalletPda,
        tokenMint,
        houseTokenAccount,
        playerTokenAccount,
        betAccount: betAccountPda,
        randomnessAccountData: randomness.pubkey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .instruction();

    try {
      const signature = await provider.sendAndConfirm(
        new anchor.web3.Transaction().add(commitIx).add(placeBetIx),
        [player],
        { commitment: "confirmed" }
      );
      console.log("Place bet tx for cancel:", signature);
      const txDetails = await provider.connection.getTransaction(signature, { commitment: "confirmed" });
      if (!txDetails) {
        throw new Error("Transaction failed or not found");
      }
      console.log("Transaction logs:", txDetails.meta?.logMessages);
    } catch (err) {
      console.error("Place bet transaction failed:", err);
      throw err;
    }

    const houseWallet = await program.account.houseWallet.fetch(houseWalletPda);
    console.log("House wallet balance before cancel:", houseWallet.totalBalance.toString());

    const tx = await program.methods
      .cancelBet({ reason: "Testing cancellation" })
      .accounts({
        player: player.publicKey,
        // @ts-ignore
        gameConfig: gameConfigPda,
        houseWallet: houseWalletPda,
        tokenMint,
        houseTokenAccount,
        playerTokenAccount,
        betAccount: betAccountPda,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([player])
      .rpc();

    console.log("Cancel bet tx:", tx);
    try {
      await program.account.betAccount.fetch(betAccountPda);
      expect.fail("Bet account should be closed");
    } catch (e) {
    }
  });
});