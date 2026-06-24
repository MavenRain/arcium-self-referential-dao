use arcis::*;

/// Confidential MPC circuits for the self-referential DAO.
///
/// These are the operational realization of the orbit-projection aggregation
/// `Aggregation act F = LeftKanExtension (orbitProjection act) F` from the
/// denotational design (see `DENOTATIONAL-CORRESPONDENCE.md`). Members cast an
/// encrypted Potts colour (one of `Q` options); the running per-colour
/// occupation `Tally` is the order parameter, accumulated as a symmetric sum
/// so that the aggregate depends only on the multiset of ballots, never on who
/// cast which one. That symmetry IS voter anonymity: the encrypted tally is the
/// quotient of the configuration by the voter-permutation action.
///
/// `adjudicate` reveals only the symmetry-broken branch (the dominant colour
/// the anonymous aggregate settled on), never the raw counts. Which regime that
/// branch belongs to (Impossibility / Consensus / Fork) is NOT decided here: it
/// is a public property of the constitution (the charter's coordination
/// pressure beta and its anonymity), so it is classified on-chain in plaintext.
#[encrypted]
mod circuits {
    use arcis::*;

    /// Per-colour occupation vector: the realized Potts order parameter.
    /// `Q = 3` colours (the q-state Potts witness with q = 3). Index a counts
    /// the ballots cast for colour a; the vector is the configuration's image
    /// under the voter-orbit projection (only the multiset survives).
    pub type Tally = [u64; 3];

    /// A single encrypted ballot: the colour (Potts spin) a member casts.
    /// `colour` is one of `0..Q`.
    pub struct Ballot {
        colour: u8,
    }

    /// Founds a charter by initializing its encrypted order parameter to the
    /// disordered (all-zero) configuration. This is the empty aggregation, the
    /// uniform reference phase `pottsUniform` before any ballot is folded in.
    #[instruction]
    pub fn found_charter(mxe: Mxe) -> Enc<Mxe, Tally> {
        let tally: Tally = [0, 0, 0];
        mxe.from_arcis(tally)
    }

    /// Folds one encrypted ballot into the running aggregate.
    ///
    /// The colour is added obliviously (Arcis turns the secret-indexed array
    /// write into an oblivious operation), so the node learns neither the
    /// colour nor which member cast it. The result is again the per-colour
    /// occupation, encrypted under the MXE. Because the update is a commutative
    /// increment, the final tally is invariant under any permutation of voters:
    /// the orbit-projection (anonymity) property holds by construction.
    #[instruction]
    pub fn cast_ballot(
        ballot_ctx: Enc<Shared, Ballot>,
        tally_ctx: Enc<Mxe, Tally>,
    ) -> Enc<Mxe, Tally> {
        let ballot = ballot_ctx.to_arcis();
        let [c0, c1, c2] = tally_ctx.to_arcis();

        // Oblivious increment via a secret-conditional STATEMENT over LOCAL
        // scalars, then rebuilt into the array: no array Index/IndexMut, no array
        // mutation, no `as` cast. This statement form is REQUIRED for correctness
        // on Arcis 0.8.5: both the secret-indexed write `tally[colour as usize] +=
        // 1` and the secret-conditional value-expression `[ if c {x} else {y}, ..]`
        // silently drop the increment (the decrypted tally stays [0,0,0]); only the
        // statement form actually accumulates. Verified end-to-end on localnet.
        // (Arcium's own voting/election examples ship the broken forms, but their
        // tests never assert the resulting tally, so the bug went unnoticed.)
        let mut n0 = c0;
        let mut n1 = c1;
        let mut n2 = c2;
        if ballot.colour == 0 {
            n0 += 1;
        } else if ballot.colour == 1 {
            n1 += 1;
        } else {
            n2 += 1;
        }
        let tally: Tally = [n0, n1, n2];

        tally_ctx.owner.from_arcis(tally)
    }

    /// Reveals the symmetry-broken branch of the realized aggregate: the
    /// dominant colour (the index carrying the largest occupation).
    ///
    /// This is the only secret the adjudication exposes. It is NOT a "winner":
    /// whether the dominant colour is a legitimate verdict, an illegitimate
    /// reading of an impossible charter, or one fork of an `S_q`-orbit of
    /// equally legitimate verdicts is decided on-chain from the charter's
    /// public constitution (coordination pressure and anonymity). The reveal of
    /// all counts is unconditional, as Arcis requires; only the index is
    /// returned, so the raw tallies never leave the MPC.
    ///
    /// In case of a tie, returns the lowest tied colour index.
    #[instruction]
    pub fn adjudicate(tally_ctx: Enc<Mxe, Tally>) -> u8 {
        let [t0, t1, t2] = tally_ctx.to_arcis();

        // Reveal all occupations first (must be unconditional in Arcis).
        let count0 = t0.reveal();
        let count1 = t1.reveal();
        let count2 = t2.reveal();

        // Largest occupation via chained `.max()` (Arcis exposes only
        // `use arcis::*`, so std::cmp / iterator methods are unavailable).
        let max_count = count0.max(count1).max(count2);

        // Index of the dominant colour, first match on a tie. This if-else-if is
        // an expression over REVEALED (plaintext) values, which Arcis lowers
        // correctly (unlike a secret-conditional value-expression).
        if count0 == max_count {
            0u8
        } else if count1 == max_count {
            1u8
        } else {
            2u8
        }
    }
}
