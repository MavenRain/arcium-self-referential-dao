# Arcium Self-Referential DAO

A confidential, self-governing DAO on Solana, built with [Arcium](https://arcium.com)
MPC. It is the **operational shadow** of the denotational design in
[`MavenRain/self-referential-dao`](https://github.com/MavenRain/self-referential-dao):
where that repo gives a DAO its honest *meaning* in Lean 4, this repo gives that
meaning a *running instance* in encrypted computation.

It began as a fork in spirit of
[`quiknode-labs/arcium-election`](https://github.com/quiknode-labs/arcium-election)
(a confidential three-option poll) and was reshaped so that it does not behave
like a poll at all. A poll crowns a plurality winner. A self-referential DAO
lifts anonymous local choices to one global verdict along the voter-orbit
quotient, classifies that verdict into one of three governance *fates*, and can
rewrite its own constitution toward a fixed point.

## What "self-referential DAO" means here

The design (in Conal Elliott's denotational style) takes the position that a DAO
is not a smart contract or a storage layout. Its meaning is the universal way to
lift anonymous local member choices `F` to one global outcome along the
voter-orbit projection: a **left Kan extension**,

```
⟦DAO⟧ = Aggregation act F = LeftKanExtension (orbitProjection act) F,
```

the central object of the [`unified-aggregation-theory`](https://github.com/MavenRain/unified-aggregation-theory)
(UAT) reservoir library. This program instantiates that design at UAT's
**q-state Potts** witness (`UnifiedAggregation.Bridge.Potts`), with `q = 3`
colours recovering the original three options. Reusing `Aggregation` inherits,
already machine-checked: voter anonymity (the orbit quotient), legitimacy (the
Lan universal property), and the Arrow trichotomy of governance fates.

Full construct-by-construct mapping: **[`DENOTATIONAL-CORRESPONDENCE.md`](DENOTATIONAL-CORRESPONDENCE.md)**.

## The three fates of self-governance

Every charter lands in exactly one regime (UAT `self_governance_trichotomy`),
decided on-chain from the charter's **public** constitution: its coordination
pressure `beta` and whether it is anonymous. The regime is a property of the
constitution `(act, F)`, not of any particular tally, exactly as in the design.

- **Impossibility** (Arrow): a *labelled* (colour-discriminating) constitution is
  not constant on `S_q`-orbits, so by the contrapositive of
  `lan_implies_orbit_constant` it admits **no** legitimate aggregation.
  Adjudication yields no verdict (`govObj = none`); there is no self-constituting
  charter.
- **Consensus** (Arrow-Debreu, `beta <= 1`): the disordered phase is the unique
  mean-field fixed point, so the verdict is object-unique. Below the critical
  pressure the legitimate verdict is the **disordered phase even if one colour
  leads the raw tally**: the constitution overrides the plurality.
- **Fork** (Schelling-Ising, `beta > 1`): the `S_q`-orbit of ordered phases
  appears, two (up to `q`) equally legitimate verdicts at the same configuration.
  Adjudication reveals which branch the anonymous aggregate fell into (the
  dominant colour); the conjugate colours are equally legitimate.

The transition sits at the critical coordination pressure `beta_c = 1`, inherited
verbatim from UAT `mean_field_bifurcation`; the equilibrium order parameter is
`m_* = (beta - 1) / beta`.

## Self-reference and self-constitution

Governance is the endo-operation on constitutions
`Gov L = orbitProjection act ⋙ L.functor`: restrict the global aggregate back to
a local rule. The `amend` instruction installs the adjudicated verdict as the
charter's new phase, the on-chain `⟦amend⟧ = Gov`. An amendment is a fixed point
(**self-constituting**) when the new phase equals the prior one: governing the
constitution returned it (`IsSelfConstituting`). A consensus verdict on a
disordered charter is such a fixed point; a fork verdict moves the phase, so it
is not (mirroring `nonzero_phase_not_fixpoint`).

## Anonymity, in two layers

- **Voter anonymity** (operational): ballots are Arcium-encrypted and folded into
  a symmetric per-colour occupation, so the aggregate depends only on the
  multiset of ballots, never on who cast which one. The encrypted tally *is* the
  quotient of the configuration by the voter-permutation action.
- **Colour symmetry** (denotational): the formal orbit quotient is along the
  `S_q` colour-relabelling action. Its spontaneous breaking above `beta_c` is the
  fork; a constitution that breaks colour-blindness (`Labelled`) is the
  impossibility regime.

## Program surface

| Instruction | Role | Denotation |
|---|---|---|
| `found_charter` | create a charter `(act, F)`, fix `beta` and anonymity, init the encrypted order parameter | a `DAORep` |
| `cast_ballot` | fold one encrypted colour into the aggregate (MPC, oblivious, anonymous) | a point of the orbit projection |
| `adjudicate` | reveal the symmetry-broken branch; classify the fate; stage a verdict | `Gov`-induced verdict + `trichotomy` |
| `amend` | install the verdict as the new phase; flag self-constitution (plaintext, no MPC) | `⟦amend⟧ = Gov`, `IsSelfConstituting` |

Three encrypted circuits (`encrypted-ixs/src/lib.rs`): `found_charter`,
`cast_ballot`, `adjudicate`. The governance logic (trichotomy, `beta_c`, the
fixed point) lives in plaintext on-chain Rust, because the regime is a public
property of the constitution.

## To run

Prerequisites: install Arcium, install Docker, and start Docker Desktop. Then:

```sh
npm test
```

`run-tests.bash` cleans the ledger, runs `arcium build`, generates the Codama
client, and runs `arcium test`. The end-to-end test
(`tests/self-referential-dao.ts`) exercises all three fates and the amend loop:
a Consensus charter that self-constitutes, a Fork charter that breaks symmetry
and does not, and an Impossibility charter that yields no verdict.

## Honest scope (read before citing)

Mirroring the design's own honesty section:

- The **verified** correspondence is the constant constitution: `adjudicate`
  classifies a charter exactly as UAT's three Potts regime witnesses
  (`potts_arrow_impossibility_regime`, `potts_disordered_arrow_debreu_regime`,
  `potts_ordered_schelling_ising_regime`) do, and self-constitution is
  single-valued at the disordered phase (`canonical_self_constituting`,
  `nonzero_phase_not_fixpoint`). For that constant constitution the fork lives in
  the realized aggregate, not in the fixed-point set.
- The **amend loop is a non-constant, order-parameter-pinning constitution**: by
  installing each verdict as the next phase, the charter can settle into and then
  fix an ordered branch. That is precisely the *prime extension* the Lean flags as
  not delivered (a genuinely bifurcating self-constitution). This program
  realizes it operationally; it is **not** machine-checked. Treat the on-chain
  self-modifying dynamics as the unverified extension, and the single-adjudication
  classification as the verified core.
- This is an on-chain program, not a proof. It does not import UAT or
  `comp-cat-rs`; the categorical layer lives in Lean and is referenced by
  citation. Arcis circuits follow the constrained Arcis DSL, and Anchor
  `#[account]` / `#[event]` structs use public fields and in-place persistence as
  the framework requires.

## License

Dual-licensed under MIT OR Apache-2.0, at your option.
