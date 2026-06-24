use anchor_lang::prelude::*;

/// Coordination pressure `beta`, as an exact rational `numerator / denominator`
/// (`denominator > 0`). This is the single public knob of the constitution. It
/// selects the governance regime through the critical pressure `beta_c = 1`
/// (UAT `mean_field_bifurcation`): at or below it the only mean-field fixed
/// point is the disordered phase; above it an `S_q`-orbit of ordered phases
/// appears. Stored as a rational so the equilibrium order parameter is exact.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, PartialEq, Eq, Debug)]
pub struct BetaPressure {
    numerator: u64,
    denominator: u64,
}

/// Build a coordination pressure from a `(numerator, denominator)` pair. The
/// pair is stored verbatim; `is_well_formed` checks `denominator > 0` (the
/// `found_charter` handler rejects an ill-formed beta before it is persisted).
impl From<(u64, u64)> for BetaPressure {
    fn from((numerator, denominator): (u64, u64)) -> Self {
        BetaPressure {
            numerator,
            denominator,
        }
    }
}

impl BetaPressure {
    pub fn numerator(&self) -> u64 {
        self.numerator
    }

    pub fn denominator(&self) -> u64 {
        self.denominator
    }

    /// A valid rational requires a nonzero denominator.
    pub fn is_well_formed(&self) -> bool {
        self.denominator > 0
    }

    /// `beta > beta_c = 1`: above the critical coordination pressure. Below or
    /// at it the disordered phase is the unique fixed point
    /// (`unique_fixed_point_paramagnetic`); above it the ordered branches are
    /// born (`bifurcation_ferromagnetic`).
    pub fn exceeds_critical(&self) -> bool {
        self.numerator > self.denominator
    }

    /// The equilibrium order-parameter magnitude `m_* = (beta - 1) / beta`, the
    /// nonzero mean-field fixed point above the critical pressure. At or below
    /// it the system sits at the disordered phase `m_* = 0`. Returned as an
    /// exact rational; the subtraction never underflows because it runs only
    /// when `exceeds_critical` holds.
    pub fn m_star(&self) -> OrderParameter {
        if self.exceeds_critical() {
            (
                i64::try_from(self.numerator - self.denominator).unwrap_or(i64::MAX),
                self.numerator,
            )
                .into()
        } else {
            (0i64, 1u64).into()
        }
    }
}

/// The equilibrium order-parameter magnitude `m_*`, an exact rational. Reported
/// in adjudication events; not stored on the charter.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct OrderParameter {
    numerator: i64,
    denominator: u64,
}

impl From<(i64, u64)> for OrderParameter {
    fn from((numerator, denominator): (i64, u64)) -> Self {
        OrderParameter {
            numerator,
            denominator,
        }
    }
}

impl OrderParameter {
    pub fn numerator(&self) -> i64 {
        self.numerator
    }

    pub fn denominator(&self) -> u64 {
        self.denominator
    }
}

/// Whether the charter's constitution is anonymous (colour-blind) or labelled
/// (colour-discriminating).
///
/// A `Labelled` constitution is not constant on `S_q`-orbits, so by the
/// contrapositive of `lan_implies_orbit_constant` it admits NO legitimate
/// aggregation: it occupies the Arrow-Impossibility regime
/// (`potts_arrow_impossibility_regime`). An `Anonymous` constitution is the
/// orbit-constant `pottsChoiceRule`; it admits the aggregation and lands in
/// Consensus or Fork according to `beta`.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, PartialEq, Eq, Debug)]
pub enum ConstitutionKind {
    /// Colour-blind, orbit-constant (`pottsChoiceRule`): admits aggregation.
    Anonymous,
    /// Colour-discriminating, non-orbit-constant (`pottsDiscreteChoiceRule`):
    /// no aggregation, hence governance impossibility.
    Labelled,
}

/// A realized constitution phase: the order parameter the aggregate settles on.
///
/// `Disordered` is the uniform reference phase `pottsUniformPhase` (`m = 0`),
/// the unique self-constituting fixed point of the constant constitution.
/// `Ordered { colour }` condenses on one colour, a symmetry-broken member of the
/// `S_q`-orbit of ordered phases, with magnitude `m_* = (beta - 1) / beta`.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, PartialEq, Eq, Debug)]
pub enum Phase {
    Disordered,
    Ordered { colour: u8 },
}

impl Phase {
    /// Whether this is the disordered reference phase. The verified design
    /// (`canonical_self_constituting`, `nonzero_phase_not_fixpoint`) shows the
    /// disordered phase is the unique self-constituting phase of the constant
    /// constitution; an ordered phase is never a fixpoint of it.
    pub fn is_disordered(&self) -> bool {
        matches!(self, Phase::Disordered)
    }
}

/// The three fates of self-governance (the UAT `trichotomy`), classified from
/// the charter's public constitution. Exactly one holds for any charter.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fate {
    /// Arrow-Impossibility: no legitimate anonymous aggregation exists, so
    /// governance is impossible and there is no verdict (`govObj = none`,
    /// `IsArrowImpossibilityRegime`).
    Impossibility,
    /// Arrow-Debreu: a single legitimate verdict per configuration. The
    /// disordered phase is the unique mean-field fixed point at `beta <= 1`
    /// (`IsArrowDebreuRegime`, `potts_disordered_arrow_debreu_regime`).
    Consensus,
    /// Schelling-Ising: two (up to `q`) equally legitimate verdicts at the same
    /// configuration, an object-fork. Above the critical pressure `beta > 1` the
    /// `S_q`-orbit of ordered phases appears (`IsSchellingIsingRegime`,
    /// `potts_ordered_schelling_ising_regime`).
    Fork,
}

impl Fate {
    /// Classify a charter into its fate from the public constitution alone. The
    /// operational reading of `self_governance_trichotomy`: the regime is a
    /// property of `(act, F)`, both public, not of any particular realization.
    pub fn classify(kind: ConstitutionKind, beta: BetaPressure) -> Fate {
        match kind {
            ConstitutionKind::Labelled => Fate::Impossibility,
            ConstitutionKind::Anonymous => {
                if beta.exceeds_critical() {
                    Fate::Fork
                } else {
                    Fate::Consensus
                }
            }
        }
    }

    /// The legitimate verdict this fate assigns, given the revealed dominant
    /// colour (the symmetry-broken branch). `None` is the clean exception-free
    /// denotation of impossibility (`govObj = none`); `Consensus` forces the
    /// disordered phase regardless of which colour led the raw tally (the
    /// constitution overrides the plurality below the critical pressure); `Fork`
    /// realizes the ordered branch the anonymous aggregate fell into.
    pub fn verdict(&self, dominant_colour: u8) -> Option<Phase> {
        match self {
            Fate::Impossibility => None,
            Fate::Consensus => Some(Phase::Disordered),
            Fate::Fork => Some(Phase::Ordered {
                colour: dominant_colour,
            }),
        }
    }

    /// The wire encoding used in events (`0` Impossibility, `1` Consensus,
    /// `2` Fork), matching the regime order of the UAT trichotomy.
    pub fn code(&self) -> u8 {
        match self {
            Fate::Impossibility => 0,
            Fate::Consensus => 1,
            Fate::Fork => 2,
        }
    }
}
