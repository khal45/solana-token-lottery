import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { SolanaTokenLottery } from "../target/types/solana_token_lottery";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";

describe("solana-token-lottery", () => {
  // Configure the client to use the local cluster.

  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const wallet = provider.wallet as anchor.Wallet;

  const program = anchor.workspace
    .SolanaTokenLottery as Program<SolanaTokenLottery>;

  it("Should init", async () => {
    let startTime: BN = new BN(0);
    let endTime: BN = new BN(1863666675);
    let ticketPrice: BN = new BN(10000); // 1000 lamports
    const initializeInstruction = await program.methods
      .initializeConfig(startTime, endTime, ticketPrice)
      .instruction();

    const blockhashWithContext = await provider.connection.getLatestBlockhash();

    const initializeTransaction = new anchor.web3.Transaction({
      feePayer: provider.wallet.publicKey,
      blockhash: blockhashWithContext.blockhash,
      lastValidBlockHeight: blockhashWithContext.lastValidBlockHeight,
    }).add(initializeInstruction);

    const signature = await anchor.web3.sendAndConfirmTransaction(
      provider.connection,
      initializeTransaction,
      [wallet.payer]
    );

    console.log("Transaction signature", signature);

    const initializeLotteryInstruction = await program.methods
      .initializeLottery()
      .accounts({
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .instruction();

    const initializeLotteryTransaction = new anchor.web3.Transaction({
      feePayer: provider.wallet.publicKey,
      blockhash: blockhashWithContext.blockhash,
      lastValidBlockHeight: blockhashWithContext.lastValidBlockHeight,
    }).add(initializeLotteryInstruction);

    const initializeLotterySignature =
      await anchor.web3.sendAndConfirmTransaction(
        provider.connection,
        initializeLotteryTransaction,
        [wallet.payer],
        { skipPreflight: true }
      );

    console.log(
      "Intialize Lottery Transaction signature",
      initializeLotterySignature
    );
  });
});
