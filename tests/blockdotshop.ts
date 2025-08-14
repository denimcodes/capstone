import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { BlockDotShop } from "../target/types/block_dot_shop";
import { before } from "mocha";
import { randomBytes } from "crypto";
import {
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SystemProgram,
  Transaction,
} from "@solana/web3.js";
import { fail } from "assert";
import {
  createAndMint,
  createNft,
  fetchMasterEditionFromSeeds,
  fetchMetadata,
  fetchMetadataFromSeeds,
  getUpdatePrimarySaleHappenedViaTokenInstructionDataSerializer,
  MasterEdition,
  Metadata,
  MPL_TOKEN_METADATA_PROGRAM_ID,
  mplTokenMetadata,
  printSupply,
} from "@metaplex-foundation/mpl-token-metadata";
import { createUmi } from "@metaplex-foundation/umi-bundle-defaults";
import {
  fromWeb3JsKeypair,
  fromWeb3JsPublicKey,
  toWeb3JsPublicKey,
} from "@metaplex-foundation/umi-web3js-adapters";
import { createMint, TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";
import {
  createSignerFromKeypair,
  keypairIdentity,
  percentAmount,
  signerIdentity,
} from "@metaplex-foundation/umi";
import { SYSTEM_PROGRAM_ID } from "@coral-xyz/anchor/dist/cjs/native/system";

describe("blockdotshop", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.getProvider();
  const wallet = provider.wallet;
  const connection = provider.connection;

  const program = anchor.workspace.BlockDotShop as Program<BlockDotShop>;
  const tokenProgram = new PublicKey(TOKEN_2022_PROGRAM_ID);
  const metadataProgram = new PublicKey(MPL_TOKEN_METADATA_PROGRAM_ID);

  const admin = Keypair.generate();
  const creator = Keypair.generate();
  const supporter = Keypair.generate();
  const nftMint = Keypair.generate();

  const seed = new BN(randomBytes(8));

  const [marketplacePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("marketplace"), seed.toArrayLike(Buffer, "le", 8)],
    program.programId
  );
  const [profilePda] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("profile"),
      creator.publicKey.toBuffer(),
      marketplacePda.toBuffer(),
    ],
    program.programId
  );
  const [membershipPda] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("membership"),
      creator.publicKey.toBuffer(),
      nftMint.publicKey.toBuffer(),
    ],
    program.programId
  );

  const confirm = async (signature: string): Promise<string> => {
    const block = await connection.getLatestBlockhash();
    await connection.confirmTransaction({
      signature,
      ...block,
    });
    return signature;
  };
  const log = async (signature: string): Promise<string> => {
    console.log(
      `Tx signature: https://explorer.solana.com/transaction/${signature}?cluster=custom&customUrl=${connection.rpcEndpoint}`
    );
    return signature;
  };

  before("Airdrop", async () => {
    const tx = new Transaction();
    [admin, creator, supporter].forEach((user) => {
      const ix = SystemProgram.transfer({
        fromPubkey: wallet.publicKey,
        toPubkey: user.publicKey,
        lamports: 1000 * LAMPORTS_PER_SOL,
      });
      tx.add(ix);
    });

    await provider.sendAndConfirm(tx);
  });

  it("Init marketplace", async () => {
    const feePercent = new BN(5);

    await program.methods
      .initMarketplace(seed, feePercent.toNumber())
      .accountsPartial({
        admin: admin.publicKey,
        marketplace: marketplacePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc()
      .then(confirm);
  });

  it("Create profile", () => {
    const uri = "";

    program.methods
      .createProfile(uri)
      .accountsPartial({
        creator: creator.publicKey,
        profile: profilePda,
        marketplace: marketplacePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator])
      .rpc()
      .then(confirm);
  });

  it("Create membership", async () => {
    const name = "Tier 1";
    const price = new BN(100);
    const tier = 1;

    const tx = await program.methods
      .createMembership(name, price, tier)
      .accountsPartial({
        creator: creator.publicKey,
        nftMint: nftMint.publicKey,
        membership: membershipPda,
        tokenProgram,
      })
      .signers([creator, nftMint])
      .rpc();
    await confirm(tx);
  });

  it("Purchase membership", () => {});

  it("Delete membership", () => {
    program.methods
      .deleteMembership()
      .accountsPartial({
        creator: creator.publicKey,
        nftMint: nftMint.publicKey,
        membership: membershipPda,
        tokenProgram,
        systemProgram: SYSTEM_PROGRAM_ID,
      })
      .rpc()
      .then(confirm);
  });

  it("Send donation", () => {
    const amount = new BN(400 * LAMPORTS_PER_SOL);
    const donation = Keypair.generate();

    program.methods
      .sendDonation(amount)
      .accountsPartial({
        creator: creator.publicKey,
        supporter: supporter.publicKey,
        profile: profilePda,
        donation: donation.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator])
      .rpc()
      .then(confirm);
  });

  it("Delete profile", () => {
    program.methods
      .deleteProfile()
      .accountsPartial({
        creator: creator.publicKey,
        profile: profilePda,
        marketplace: marketplacePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator])
      .rpc()
      .then(confirm);
  });

  it("Close marketplace", () => {
    program.methods
      .closeMarketplace()
      .accountsPartial({
        admin: admin.publicKey,
        marketplace: marketplacePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc()
      .then(confirm);
  });
});
