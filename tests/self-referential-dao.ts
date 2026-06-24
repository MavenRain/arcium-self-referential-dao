// End-to-end demonstration of the Arcium self-referential DAO.
//
// This exercises the full self-governance loop and all three fates of the UAT
// trichotomy (see DENOTATIONAL-CORRESPONDENCE.md):
//
//   A. Consensus (Arrow-Debreu): an anonymous charter with coordination
//      pressure beta <= 1. Members cast confidential ballots; adjudication
//      forces the disordered verdict regardless of the plurality; amending it
//      is a fixed point (self-constituting).
//   B. Fork (Schelling-Ising): an anonymous charter with beta > 1. Adjudication
//      reveals the symmetry-broken dominant colour (one branch of an S_q-orbit
//      of equally legitimate verdicts); amending moves the phase off the
//      disordered constitution, so it is NOT a fixed point.
//   C. Impossibility (Arrow): a labelled (non-anonymous) charter admits no
//      legitimate aggregation; adjudication yields no verdict, and amend fails.
//
// Requires a local Arcium environment (Arcium 0.6.6+, Docker, a Solana
// validator); run via `npm test`. Assertions read decoded Charter state, which
// is the on-chain record of the governance dynamics.

import { getSetComputeUnitLimitInstruction } from "@solana-program/compute-budget";
import { randomBytes } from "crypto";
import { connect, type Connection } from "solana-kite";
import {
  type KeyPairSigner,
  type Address,
  type Instruction,
  address,
  lamports,
  getProgramDerivedAddress,
  getAddressEncoder,
  getU32Encoder,
} from "@solana/kit";
import { RescueCipher } from "./arcium-solana-kit/rescue-cipher.js";
import {
  getArciumClusterOffset,
  getMXEAccountAddress,
  getMempoolAccountAddress,
  getComputationDefinitionAccountAddress,
  getExecutingPoolAccountAddress,
  getComputationAccountAddress,
  getClusterAccountAddress,
  awaitComputationFinalization,
  getComputationDefinitionAccountOffset,
  deserializeLE,
  buildFinalizeCompDefInstruction,
  getMXELutAccountAddress,
  getLutProgramAddress,
  getRandomBigInt,
  makeClientSideKeys,
} from "./arcium-solana-kit/helpers.js";
import * as os from "os";
import { describe, test, before } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import assert from "node:assert/strict";
import {
  getInitFoundCharterCompDefInstruction,
  getInitCastBallotCompDefInstruction,
  getInitAdjudicateCompDefInstruction,
  getFoundCharterInstructionAsync,
  getCastBallotInstructionAsync,
  getAdjudicateInstructionAsync,
  getAmendInstructionAsync,
  fetchCharter,
} from "../dist/self_referential_dao-client/index.js";
import idl from "../target/idl/self_referential_dao.json" with { type: "json" };

describe("Self-referential DAO", () => {
  // Program ID read from the IDL (Arcium generates a fresh ID per environment).
  const PROGRAM_ID = address(idl.address);

  let connection: Connection;
  const arciumClusterOffset = getArciumClusterOffset();

  // Three Potts colours = three options (q = 3).
  const COLOUR_NAMES: Array<string> = ["Amber", "Cyan", "Magenta"];
  const colourName = (i: number): string => COLOUR_NAMES[i] ?? `Colour ${i}`;

  // The DAO founder; only they may adjudicate and amend.
  let founder: KeyPairSigner;

  // Derive the charter PDA for a given founder + id (seeds: "charter", authority, id_le).
  const charterAddress = async (
    authority: Address,
    id: number
  ): Promise<Address> => {
    const [pda] = await getProgramDerivedAddress({
      programAddress: PROGRAM_ID,
      seeds: [
        Buffer.from("charter"),
        getAddressEncoder().encode(authority),
        getU32Encoder().encode(id),
      ],
    });
    return pda;
  };

  before(async () => {
    connection = connect("localnet");
    founder = await connection.loadWalletFromFile(
      `${os.homedir()}/.config/solana/id.json`
    );

    // Computation definitions are persistent PDAs registering the encrypted
    // instructions; initialized once per deployment.
    await initCompDef(
      "found_charter",
      getInitFoundCharterCompDefInstruction,
      "Found charter",
      true
    );
    await initCompDef(
      "cast_ballot",
      getInitCastBallotCompDefInstruction,
      "Cast ballot",
      false
    );
    await initCompDef(
      "adjudicate",
      getInitAdjudicateCompDefInstruction,
      "Adjudicate",
      false
    );
  });

  // Found a charter with the given constitution (beta = num/den, anonymous or labelled).
  const foundCharter = async (
    id: number,
    descriptor: string,
    betaNumerator: number,
    betaDenominator: number,
    labelled: boolean
  ): Promise<void> => {
    const nonce = randomBytes(16);
    const computationOffset = getRandomBigInt();

    const ix = await getFoundCharterInstructionAsync({
      payer: founder,
      computationAccount: await getComputationAccountAddress(
        connection,
        arciumClusterOffset,
        computationOffset
      ),
      clusterAccount: await getClusterAccountAddress(connection, arciumClusterOffset),
      mxeAccount: await getMXEAccountAddress(connection, PROGRAM_ID),
      mempoolAccount: await getMempoolAccountAddress(connection, arciumClusterOffset),
      executingPool: await getExecutingPoolAccountAddress(connection, arciumClusterOffset),
      compDefAccount: await getComputationDefinitionAccountAddress(
        connection,
        PROGRAM_ID,
        getComputationDefinitionAccountOffset("found_charter")
      ),
      computationOffset,
      id,
      descriptor,
      betaNumerator,
      betaDenominator,
      labelled,
      nonce: deserializeLE(nonce),
    });

    await connection.sendTransactionFromInstructions({
      feePayer: founder,
      instructions: [ix],
      skipPreflight: true,
    });
    await awaitComputationFinalization(computationOffset, PROGRAM_ID, "confirmed");
    // Wait for the founding callback to install the real encrypted order
    // parameter before any ballot folds into it.
    await waitForCharter(id, tallyInitialized, "founding callback");

    const kind = labelled ? "labelled" : "anonymous";
    console.log(
      `📜 Founded ${kind} charter ${id} "${descriptor}" at beta = ${betaNumerator}/${betaDenominator}`
    );
  };

  // Cast one confidential ballot (a Potts colour) into a charter.
  const castBallot = async (
    voter: KeyPairSigner,
    voterName: string,
    id: number,
    colour: number
  ): Promise<void> => {
    const keys = await makeClientSideKeys(PROGRAM_ID);
    const cipher = new RescueCipher(keys.sharedSecret);
    const nonce = randomBytes(16);
    const ciphertext = cipher.encrypt([BigInt(colour)], nonce);
    const computationOffset = getRandomBigInt();

    const ix = await getCastBallotInstructionAsync({
      payer: voter,
      computationAccount: await getComputationAccountAddress(
        connection,
        arciumClusterOffset,
        computationOffset
      ),
      clusterAccount: await getClusterAccountAddress(connection, arciumClusterOffset),
      mxeAccount: await getMXEAccountAddress(connection, PROGRAM_ID),
      mempoolAccount: await getMempoolAccountAddress(connection, arciumClusterOffset),
      executingPool: await getExecutingPoolAccountAddress(connection, arciumClusterOffset),
      compDefAccount: await getComputationDefinitionAccountAddress(
        connection,
        PROGRAM_ID,
        getComputationDefinitionAccountOffset("cast_ballot")
      ),
      authority: founder.address,
      computationOffset,
      charterId: id,
      colour: new Uint8Array(ciphertext[0]),
      ballotEncryptionPubkey: keys.publicKey,
      ballotNonce: deserializeLE(nonce),
    });

    // Fingerprint the tally before this ballot so we can confirm its increment
    // has been PERSISTED (not merely finalized) before the next ballot folds into
    // it. Without this, a finalized-but-unpersisted ballot is read as the stale
    // tally and its increment is lost (the Fork bug: Magenta votes dropped).
    const before = tallyKey(await readCharter(id));

    await connection.sendTransactionFromInstructions({
      feePayer: voter,
      instructions: [ix],
      skipPreflight: true,
    });
    await awaitComputationFinalization(computationOffset, PROGRAM_ID, "confirmed");
    await waitForCharter(
      id,
      (c) => tallyKey(c) !== before,
      `${voterName}'s ballot callback`
    );
    console.log(`🗳️  ${voterName} cast ${colourName(colour)} into charter ${id}`);
  };

  // Adjudicate a charter (founder only): classify its fate and stage a verdict.
  const adjudicate = async (id: number): Promise<void> => {
    const computationOffset = getRandomBigInt();
    const ix = await getAdjudicateInstructionAsync({
      payer: founder,
      computationAccount: await getComputationAccountAddress(
        connection,
        arciumClusterOffset,
        computationOffset
      ),
      clusterAccount: await getClusterAccountAddress(connection, arciumClusterOffset),
      mxeAccount: await getMXEAccountAddress(connection, PROGRAM_ID),
      mempoolAccount: await getMempoolAccountAddress(connection, arciumClusterOffset),
      executingPool: await getExecutingPoolAccountAddress(connection, arciumClusterOffset),
      compDefAccount: await getComputationDefinitionAccountAddress(
        connection,
        PROGRAM_ID,
        getComputationDefinitionAccountOffset("adjudicate")
      ),
      computationOffset,
      id,
    });

    await connection.sendTransactionFromInstructions({
      feePayer: founder,
      instructions: [ix],
      skipPreflight: true,
    });
    await awaitComputationFinalization(computationOffset, PROGRAM_ID, "confirmed");
    console.log(`⚖️  Adjudicated charter ${id}`);
  };

  // Amend a charter (founder only): install the verdict as the new phase.
  const amend = async (id: number): Promise<void> => {
    const ix = await getAmendInstructionAsync({ payer: founder, id });
    await connection.sendTransactionFromInstructions({
      feePayer: founder,
      instructions: [ix],
      skipPreflight: true,
    });
    console.log(`🔁 Amended charter ${id}`);
  };

  const readCharter = async (id: number) => {
    const account = await fetchCharter(connection.rpc, await charterAddress(founder.address, id));
    return account.data;
  };

  type CharterData = Awaited<ReturnType<typeof readCharter>>;

  // awaitComputationFinalization resolves on the Arcium *finalization event*,
  // which is NOT atomic with the user-program *callback* that persists charter
  // state. A dependent instruction issued immediately can race ahead of that
  // write (observed as #6004 NoPendingVerdict on amend, and as lost ballot
  // increments yielding the wrong dominant colour). The correct client pattern
  // is to poll the persisted charter state for the callback's effect before
  // issuing the dependent instruction.
  const waitForCharter = async (
    id: number,
    predicate: (c: CharterData) => boolean,
    label: string,
    maxAttempts = 180
  ): Promise<void> => {
    for (let attempt = 0; attempt < maxAttempts; attempt++) {
      if (predicate(await readCharter(id))) return;
      await sleep(500);
    }
    throw new Error(`Timed out waiting for ${label} on charter ${id}`);
  };

  // Serialized fingerprint of the encrypted tally; changes whenever a ballot
  // callback re-encrypts the order parameter (the plaintext increments, so the
  // ciphertext changes regardless of nonce reuse).
  const tallyKey = (c: CharterData): string =>
    c.tally.map((row) => Array.from(row as Iterable<number>).join(",")).join("|");

  // The founding callback replaces the all-zero placeholder bytes with the real
  // MPC-encrypted disordered phase; until then the tally is not yet usable.
  const tallyInitialized = (c: CharterData): boolean =>
    c.tally.some((row) => Array.from(row as Iterable<number>).some((b) => b !== 0));

  // The adjudication callback stages a verdict (Some) for Consensus and Fork; an
  // impossible charter leaves it None. Gate amend behind this so it never races
  // ahead of the callback that writes the verdict (#6004 NoPendingVerdict).
  const pendingVerdictStaged = (c: CharterData): boolean =>
    c.pendingVerdict.__option === "Some";

  test("A. Consensus: an anonymous charter at beta <= 1 self-constitutes", async () => {
    const id = 1001;
    await foundCharter(id, "Disordered consensus", 1, 2, false); // beta = 1/2 <= 1

    const [alice, bob, carol] = await connection.createWallets(3, {
      airdropAmount: lamports(1_000_000_000n),
    });
    // Even with a clear plurality, beta <= 1 forces the disordered verdict.
    await castBallot(alice, "Alice", id, 0);
    await castBallot(bob, "Bob", id, 0);
    await castBallot(carol, "Carol", id, 1);

    await adjudicate(id);
    // Wait for the adjudication callback to stage the verdict before amending;
    // amend reads pending_verdict and racing it yields #6004 NoPendingVerdict.
    await waitForCharter(id, pendingVerdictStaged, "adjudication callback");
    const afterAdjudication = await readCharter(id);
    // Consensus stages the DISORDERED verdict, overriding the plurality colour 0
    // (beta <= 1 forces the disordered phase regardless of the raw tally).
    const consensusVerdict = afterAdjudication.pendingVerdict;
    assert.equal(consensusVerdict.__option, "Some");
    assert.equal(
      (consensusVerdict as { value: { __kind: string } }).value.__kind,
      "Disordered"
    );

    await amend(id);
    const afterAmendment = await readCharter(id);
    assert.equal(afterAmendment.epoch, 1n);
    assert.equal(afterAmendment.selfConstituting, true);
    assert.equal(afterAmendment.phase.__kind, "Disordered");
    console.log("✅ Consensus charter is self-constituting at the disordered phase");
  });

  test("B. Fork: an anonymous charter at beta > 1 breaks symmetry", async () => {
    const id = 1002;
    await foundCharter(id, "Ordered fork", 2, 1, false); // beta = 2 > 1

    const [dave, erin, frank] = await connection.createWallets(3, {
      airdropAmount: lamports(1_000_000_000n),
    });
    // Plurality on colour 2 (Magenta) selects which fork branch is realized.
    await castBallot(dave, "Dave", id, 2);
    await castBallot(erin, "Erin", id, 2);
    await castBallot(frank, "Frank", id, 0);

    await adjudicate(id);
    // Wait for the adjudication callback to stage the verdict before amending.
    await waitForCharter(id, pendingVerdictStaged, "adjudication callback");
    await amend(id);
    const afterAmendment = await readCharter(id);
    assert.equal(afterAmendment.epoch, 1n);
    // Above the critical pressure the verdict is an ordered phase, NOT a fixed
    // point of the disordered constitution.
    assert.equal(afterAmendment.selfConstituting, false);
    assert.equal(afterAmendment.phase.__kind, "Ordered");
    // The realized branch is the PLURALITY colour: Magenta (2), cast twice, beats
    // Amber (0), cast once -> tally [1, 0, 2], dominant index 2. This is the
    // assertion the old suite lacked, which let the lost-increment bug hide.
    assert.equal(Number((afterAmendment.phase as { colour: number }).colour), 2);
    console.log(
      `✅ Fork charter broke symmetry onto ${colourName(
        Number((afterAmendment.phase as { colour: number }).colour)
      )}; not self-constituting`
    );
  });

  test("C. Impossibility: a labelled charter admits no verdict", async () => {
    const id = 1003;
    await foundCharter(id, "Non-anonymous", 2, 1, true); // labelled => impossibility

    const [grace] = await connection.createWallets(1, {
      airdropAmount: lamports(1_000_000_000n),
    });
    await castBallot(grace, "Grace", id, 1);

    await adjudicate(id);
    const afterAdjudication = await readCharter(id);
    // govObj = none: no pending verdict was staged.
    assert.equal(afterAdjudication.pendingVerdict.__option, "None");

    // Amending an impossible charter fails (nothing to amend).
    await assert.rejects(async () => amend(id));
    console.log("✅ Labelled charter is impossible: no verdict, amend rejected");
  });

  // Initialize a computation definition, mirroring the upstream pattern.
  const initCompDef = async (
    circuitName: "found_charter" | "cast_ballot" | "adjudicate",
    getInitInstruction: (params: {
      payer: KeyPairSigner;
      mxeAccount: Address;
      compDefAccount: Address;
      addressLookupTable: Address;
      lutProgram: Address;
    }) => Instruction,
    displayName: string,
    needsComputeBudget: boolean
  ): Promise<void> => {
    const offset = getComputationDefinitionAccountOffset(circuitName);
    const compDefPDA = await getComputationDefinitionAccountAddress(
      connection,
      PROGRAM_ID,
      offset
    );

    const existing = await connection.rpc.getAccountInfo(compDefPDA).send();
    if (existing.value) {
      console.log(`${displayName} computation definition already exists, skipping`);
      return;
    }

    const initInstruction = getInitInstruction({
      payer: founder,
      mxeAccount: await getMXEAccountAddress(connection, PROGRAM_ID),
      compDefAccount: compDefPDA,
      addressLookupTable: await getMXELutAccountAddress(connection, PROGRAM_ID),
      lutProgram: getLutProgramAddress(),
    });

    const instructions: Array<Instruction> = [];
    if (needsComputeBudget) {
      instructions.push(getSetComputeUnitLimitInstruction({ units: 1_400_000 }));
    }
    instructions.push(initInstruction);

    await connection.sendTransactionFromInstructions({
      feePayer: founder,
      instructions,
      skipPreflight: true,
    });

    const finalizeInstruction = await buildFinalizeCompDefInstruction(
      connection,
      founder,
      Buffer.from(offset).readUInt32LE(),
      PROGRAM_ID
    );
    await connection.sendTransactionFromInstructions({
      feePayer: founder,
      instructions: [finalizeInstruction],
      skipPreflight: true,
    });
    console.log(`Initialized ${displayName} computation definition`);
  };
});
