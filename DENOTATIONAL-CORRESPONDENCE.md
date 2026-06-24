# Denotational Correspondence

This file maps every on-chain construct in this program to its meaning in the
denotational design ([`MavenRain/self-referential-dao`](https://github.com/MavenRain/self-referential-dao),
`SelfReferentialDAO.lean`) and the q-state Potts witness it instantiates
([`MavenRain/unified-aggregation-theory`](https://github.com/MavenRain/unified-aggregation-theory),
`UnifiedAggregation/Bridge/Potts.lean`). The program is the operational shadow of
that design: each instruction and account field denotes a piece of the single
semantic object `Aggregation act F = LeftKanExtension (orbitProjection act) F`.

The design is generic over a representation `DAORep (act, F)`; this program fixes
the canonical Potts witness `act = pottsConfigAction n q`, `q = 3`.

## Configuration and anonymity

| On-chain | Lean denotation | Notes |
|---|---|---|
| a member casting a colour `0..Q` | a site of `PottsConfig n q = Fin n -> Fin q` | `Q = 3` colours |
| the encrypted per-colour `Tally` (`[u64; 3]`) | the configuration's image under the orbit projection | only the multiset survives |
| Arcium encryption + symmetric fold in `cast_ballot` | voter anonymity (invariance under the `S_n` voter permutation) | operational layer |
| the `S_q` colour action | `pottsConfigAction n q : GAction (SymmetricGroup q) (PottsConfigCat n q)` | the formal orbit quotient |
| anonymity is a theorem, not an axiom | `lan_implies_orbit_constant` | aggregation forces orbit-constancy |

## Constitution and coordination pressure

| On-chain | Lean denotation | Notes |
|---|---|---|
| `BetaPressure { numerator, denominator }` | the inverse temperature `beta : Rat` | the single public knob |
| `BetaPressure::exceeds_critical` (`num > den`) | `beta > beta_c = 1` | the bifurcation point |
| `ConstitutionKind::Anonymous` | `pottsChoiceRule n q beta = constIndiscrete (pottsUniformPhase q beta)` | orbit-constant; admits aggregation |
| `ConstitutionKind::Labelled` | `pottsDiscreteChoiceRule n q` (the identity, non-orbit-constant) | admits no aggregation |
| `Phase::Disordered` | `pottsUniformPhase q beta` (`pottsUniform q = fun _ => 0`) | the disordered reference phase |
| `Phase::Ordered { colour }` | a symmetry-broken phase `pottsOrdered q a m_*` | condenses on one colour |
| `BetaPressure::m_star` = `(num - den)/num` | `m_* = (beta - 1)/beta` from `bifurcation_ferromagnetic` | rational self-consistency `m * (1 + |beta*m|) = beta*m` |

The self-consistency `IsMeanFieldFixedPoint beta m := m * (1 + |beta*m|) = beta*m`
uses the rational sigmoid `r(x) = x/(1+|x|)`; `unique_fixed_point_paramagnetic`
forces `m = 0` at `beta <= 1`, and `bifurcation_ferromagnetic` gives `+/- (beta-1)/beta`
at `beta > 1`.

## The three fates (`Fate::classify`)

`Fate::classify(kind, beta)` is the operational `self_governance_trichotomy`: the
regime is read off the public constitution, not any realization.

| `Fate` | Lean regime | Witness |
|---|---|---|
| `Impossibility` (`Labelled`) | `IsArrowImpossibilityRegime act F`, `govObj = none` | `potts_arrow_impossibility_regime` |
| `Consensus` (`Anonymous`, `beta <= 1`) | `IsArrowDebreuRegime act F` (object-unique Lan) | `potts_disordered_arrow_debreu_regime` |
| `Fork` (`Anonymous`, `beta > 1`) | `IsSchellingIsingRegime act F` (object-distinct Lans) | `potts_ordered_schelling_ising_regime` |

`Fate::verdict(dominant_colour)` is the verdict each fate assigns: `None` for
impossibility (the clean exception-free reading of `govObj_none_iff_impossible`),
`Phase::Disordered` for consensus (the unique fixed point overriding the
plurality), `Phase::Ordered { dominant_colour }` for the realized fork branch.

## Self-reference (`adjudicate` + `amend`)

| On-chain | Lean denotation |
|---|---|
| `adjudicate` reveals the dominant colour; the callback classifies the fate and stages `pending_verdict` | the `Gov`-induced verdict `(Gov L).obj X = L.functor.obj <X>` plus `trichotomy` |
| `amend` installs the verdict as the new phase | `Gov L = orbitProjection act ⋙ L.functor`; `⟦amend⟧ = Gov` (`govPhi_canonical_eq_gov`, `hom_amend`) |
| `self_constituting = (new_phase == prior_phase)` | `IsFixedPointObj L := ∀ X, (Gov L).obj X = F.obj X`; `IsSelfConstituting F := ∃ L, IsFixedPointObj L` |
| consensus verdict on a disordered charter is a fixed point | `canonical_self_constituting` (the disordered phase self-constitutes at every `beta`) |
| a fork verdict is not a fixed point of the disordered constitution | `nonzero_phase_not_fixpoint` |

## Honest scope

The design proves its correspondence for the **constant** constitution
`pottsChoiceRule` (`= constIndiscrete (pottsUniformPhase q beta)`). Against that
constitution, `IsSelfConstituting` is single-valued at the disordered phase
(`self_constitution_unique_zero_phase`): it does NOT bifurcate, and the fork lives
only in the cardinality of object-distinct aggregations (`fork_transition`,
inheriting `beta_c = 1` from `mean_field_bifurcation`).

The on-chain **single adjudication** matches this verified core exactly: the fate
classification and the `consensus => self-constituting`, `fork => not` outcomes
are the operational images of the Potts regime witnesses and of
`canonical_self_constituting` / `nonzero_phase_not_fixpoint`.

The on-chain **amend loop** goes beyond it. By installing each verdict as the
next phase, the charter realizes a non-constant, order-parameter-pinning
constitution: a fork branch, once installed and re-adjudicated, becomes a fixed
point of the self-modified constitution. That is exactly the *prime extension*
the design flags as not delivered (a genuinely bifurcating self-constitution). It
is realized here operationally and is **not** machine-checked. Cite the
single-adjudication classification as the verified correspondence; treat the
self-modifying dynamics as the unverified extension.

Out of scope here as in the design: treasury (a monoidal target), quorum (a
subobject construct), and proposal functoriality over a non-discrete
configuration category.
