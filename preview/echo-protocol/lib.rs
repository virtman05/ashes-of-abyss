//! Draft NG+3 Echo publication boundary. No network, storage, auth or rating
//! implementation. Only a trusted backend may implement Authority. Nothing
//! in a browser/local save can construct a trusted source in production.
#![forbid(unsafe_code)]
pub const PROTOCOL_VERSION: u16 = 1;
pub const CONSENT_REVISION: u16 = 1;
pub const MAX_NG: u8 = 4;
pub const TALENT_CAP: u32 = 10;
const REQUIRED_CAMPAIGNS: u8 = 0b0_1111; // NG, NG+1, NG+2, NG+3, both boss chapters

pub const CLASSES: &[&str] = &["samurai", "barbarian", "archer", "mage"];
pub const WEAPONS: &[&str] = &[
    "katana", "storm", "axe", "maul", "recurve", "longbow", "staff", "orb",
];
pub const ARMORS: &[&str] = &["ronin", "guard", "wind"];
pub const PIECES: &[&str] = &["plain", "guard", "wind"];
pub const GEAR: &[&str] = &[
    "seal",
    "fang",
    "amber",
    "scout",
    "ash",
    "execution",
    "mirror",
    "bastion",
    "oath",
];
pub const RELICS: &[&str] = &["crown", "eclipse"];
pub const RUNES: &[&str] = &["blood", "ember", "frost", "venom"];
pub const TECHNIQUES: &[&str] = &[
    "riposte",
    "follow-through",
    "wind-step",
    "crimson-mark",
    "berserk",
    "eagle-eye",
    "arrow-chain",
    "resonance",
    "ash-circle",
];
pub const CARDS: &[&str] = &["edge", "echo", "focus", "aftershock", "breath", "shell"];

pub type RunRef = [u8; 16];
pub type EchoId = [u8; 16];
pub type RulesetId = [u8; 32];
/// Opaque authenticated session reference, checked by the server adapter.
/// Not serialized in an echo, not an account identifier or browser lease.
pub type Session = [u8; 32];

/// Strict public snapshot shape, values are rule IDs, not client-supplied stats.
/// This struct is a model, not an implemented JSON decoder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loadout {
    pub class: String,
    pub weapon: String,
    pub armor: String,
    pub head: String,
    pub hands: String,
    pub feet: String,
    pub talisman: Option<String>,
    pub boss_relic: Option<String>,
    pub rune: Option<String>,
    pub technique: Option<String>,
    pub cards: Vec<String>,
    pub talents: u16,
    pub forge_weapon: u8,
    pub forge_armor: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EchoSnapshot {
    pub protocol: u16,
    pub ruleset: RulesetId,
    /// Independently random server-generated identifier, not a hash of the
    /// account, run token, nickname, IP or other identifying information.
    pub echo_id: EchoId,
    pub loadout: Loadout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub protocol: u16,
    pub run_ref: RunRef,
}
/// These states are set only by a server after authoritative run transitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Victory,
    Camp,     // no active visit/pending combat; stable loadout
    EchoNode, // unavailable until a server implements and verifies this route node
    Other,
}

/// PRIVATE backend record. Never deserialize from a browser request or expose
/// it in an EchoSnapshot. It comes from authenticated, server-owned state.
#[derive(Clone, Debug)]
pub struct VerifiedSource {
    pub run_ref: RunRef,
    pub ruleset: RulesetId,
    pub cycle: u8,
    /// Bit i set only after that full two-chapter campaign was verified by
    /// authoritative combat, route, economy and progression logic.
    pub verified_campaigns: u8,
    pub state: RunState,
    pub loadout: Loadout,
    pub earned_talent_points: u8,
    /// Server-owned current inventory; bit positions are GEAR and RELICS.
    pub owned_gear: u16,
    pub owned_relics: u8,
    /// Exact server-authoritative ranks per specific item, not kind maxima.
    pub weapon_ranks: [u8; 8],
    pub armor_ranks: [u8; 3],
    /// Current-cycle legally chosen cards (not inherited from earlier cycles).
    pub chosen_cards: u8,
    /// Set from explicit, current, revocable opt-in recorded by the server.
    pub consent_revision: Option<u16>,
    pub reserved_echo_id: Option<EchoId>,
}

/// TRUST BOUNDARY: future server implements authenticated ownership lookup,
/// verification and transaction semantics. Local client storage, unsigned
/// replays, postMessage results and 'proof' fields are not an implementation.
pub trait Authority {
    fn lookup(&self, session: &Session, run_ref: RunRef) -> Option<VerifiedSource>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    UnsupportedProtocol,
    UnverifiedRun,
    RulesetMismatch,
    Ng3Incomplete,
    NotSafePoint,
    NoConsent,
    InvalidEchoId,
    UnknownItem,
    WrongClass,
    InvalidTalents,
    InvalidCards,
    InvalidForgeRank,
    NotEarned,
}

fn index(list: &[&str], id: &str) -> Result<usize, Reject> {
    list.iter()
        .position(|v| *v == id)
        .ok_or(Reject::UnknownItem)
}
fn optional_index(list: &[&str], id: &Option<String>) -> Result<Option<usize>, Reject> {
    id.as_deref().map(|id| index(list, id)).transpose()
}
fn bits(cards: &[String]) -> Result<u8, Reject> {
    if cards.len() > 3 {
        return Err(Reject::InvalidCards);
    }
    let mut mask = 0;
    for card in cards {
        let bit = 1 << index(CARDS, card)?;
        if mask & bit != 0 {
            return Err(Reject::InvalidCards);
        }
        mask |= bit;
    }
    Ok(mask)
}
fn talent_mask_valid(mask: u16) -> bool {
    mask <= 0x3fff
        && mask.count_ones() <= TALENT_CAP
        && !(mask & (1 << 6) != 0 && mask & (1 << 8) != 0)
        && (0..7)
            .all(|branch| mask & (1 << (branch * 2 + 1)) == 0 || mask & (1 << (branch * 2)) != 0)
}

/// Structural validation is strict: the current browser and Duel silently
/// normalize some illegal IDs; never accept that fallback as a network proof.
pub fn validate_loadout(l: &Loadout) -> Result<(), Reject> {
    let class = index(CLASSES, &l.class)?;
    let weapon = index(WEAPONS, &l.weapon)?;
    if weapon / 2 != class {
        return Err(Reject::WrongClass);
    }
    index(ARMORS, &l.armor)?;
    for item in [&l.head, &l.hands, &l.feet] {
        index(PIECES, item)?;
    }
    optional_index(GEAR, &l.talisman)?;
    optional_index(RELICS, &l.boss_relic)?;
    optional_index(RUNES, &l.rune)?;
    if let Some(tech) = optional_index(TECHNIQUES, &l.technique)? {
        let allowed = match tech {
            0 => class == 0,
            1..=3 => class <= 1,
            4 => class == 1,
            5..=6 => class == 2,
            7..=8 => class == 3,
            _ => false,
        };
        if !allowed {
            return Err(Reject::WrongClass);
        }
    }
    bits(&l.cards)?;
    if !talent_mask_valid(l.talents) {
        return Err(Reject::InvalidTalents);
    }
    if l.forge_weapon > 3 || l.forge_armor > 3 {
        return Err(Reject::InvalidForgeRank);
    }
    Ok(())
}
/// A decoded network snapshot can be structurally checked, but this function
/// is NOT proof it is server-issued. A trusted server response is still required.
pub fn validate_shape(snapshot: &EchoSnapshot, active_rules: RulesetId) -> Result<(), Reject> {
    if snapshot.protocol != PROTOCOL_VERSION {
        return Err(Reject::UnsupportedProtocol);
    }
    if active_rules == [0; 32] || snapshot.ruleset != active_rules {
        return Err(Reject::RulesetMismatch);
    }
    if snapshot.echo_id == [0; 16] {
        return Err(Reject::InvalidEchoId);
    }
    validate_loadout(&snapshot.loadout)
}

fn run_for(
    authority: &impl Authority,
    session: &Session,
    request: Request,
    active_rules: RulesetId,
) -> Result<VerifiedSource, Reject> {
    if request.protocol != PROTOCOL_VERSION {
        return Err(Reject::UnsupportedProtocol);
    }
    if request.run_ref == [0; 16] || *session == [0; 32] {
        return Err(Reject::UnverifiedRun);
    }
    let r = authority
        .lookup(session, request.run_ref)
        .ok_or(Reject::UnverifiedRun)?;
    if r.run_ref != request.run_ref {
        return Err(Reject::UnverifiedRun);
    }
    if active_rules == [0; 32] || r.ruleset != active_rules {
        return Err(Reject::RulesetMismatch);
    }
    if r.verified_campaigns & REQUIRED_CAMPAIGNS != REQUIRED_CAMPAIGNS
        || r.verified_campaigns & !0x1f != 0
        || !(3..=MAX_NG).contains(&r.cycle)
    {
        return Err(Reject::Ng3Incomplete);
    }
    // Completion of cycle 4 must agree with its authoritative state.
    let expected = if r.cycle == 4 && r.state == RunState::Victory {
        0x1f
    } else {
        0x0f
    };
    if r.verified_campaigns != expected {
        return Err(Reject::Ng3Incomplete);
    }
    Ok(r)
}
fn validate_earned(r: &VerifiedSource) -> Result<(), Reject> {
    let l = &r.loadout;
    validate_loadout(l)?;
    if u32::from(r.earned_talent_points) > TALENT_CAP
        || l.talents.count_ones() > u32::from(r.earned_talent_points)
    {
        return Err(Reject::NotEarned);
    }
    if r.owned_gear & !0x1ff != 0
        || r.owned_relics != 0x3
        || r.chosen_cards & !0x3f != 0
        || r.weapon_ranks
            .iter()
            .chain(r.armor_ranks.iter())
            .any(|&v| v > 3)
    {
        return Err(Reject::NotEarned);
    }
    let class = index(CLASSES, &l.class)?;
    if r.weapon_ranks
        .iter()
        .enumerate()
        .any(|(i, &v)| i / 2 != class && v != 0)
    {
        return Err(Reject::NotEarned);
    }
    if optional_index(GEAR, &l.talisman)?.is_some_and(|i| r.owned_gear & (1 << i) == 0)
        || optional_index(RELICS, &l.boss_relic)?.is_some_and(|i| r.owned_relics & (1 << i) == 0)
        || bits(&l.cards)? != r.chosen_cards
        || l.forge_weapon != r.weapon_ranks[index(WEAPONS, &l.weapon)?]
        || l.forge_armor != r.armor_ranks[index(ARMORS, &l.armor)?]
    {
        return Err(Reject::NotEarned);
    }
    Ok(())
}

/// Prepare an anonymous projection from the verified server record. It is
/// NOT published: the backend must transactionally check consent + ownership
/// + exact source/version again and persist an idempotent reservation.
pub fn prepare_publication(
    authority: &impl Authority,
    session: &Session,
    request: Request,
    active_rules: RulesetId,
) -> Result<EchoSnapshot, Reject> {
    let r = run_for(authority, session, request, active_rules)?;
    if !matches!(
        (r.cycle, r.state),
        (3, RunState::Victory) | (4, RunState::Victory | RunState::Camp)
    ) {
        return Err(Reject::NotSafePoint);
    }
    if r.consent_revision != Some(CONSENT_REVISION) {
        return Err(Reject::NoConsent);
    }
    validate_earned(&r)?;
    let mut loadout = r.loadout;
    // Card semantics are a set. Canonicalize stable order for future signing.
    loadout
        .cards
        .sort_unstable_by_key(|s| CARDS.iter().position(|id| *id == s));
    let snapshot = EchoSnapshot {
        protocol: PROTOCOL_VERSION,
        ruleset: active_rules,
        echo_id: r.reserved_echo_id.ok_or(Reject::InvalidEchoId)?,
        loadout,
    };
    validate_shape(&snapshot, active_rules)?;
    Ok(snapshot)
}

/// Gate only. It creates no match or opponent, selects no ranking, and
/// exposes no snapshot. Server still must choose genuine consented matching
/// snapshots, exclude self, verify the rating and charge any reward once.
pub fn authorize_encounter(
    authority: &impl Authority,
    session: &Session,
    request: Request,
    active_rules: RulesetId,
) -> Result<(), Reject> {
    let r = run_for(authority, session, request, active_rules)?;
    if r.cycle != 4 || r.state != RunState::EchoNode {
        return Err(Reject::NotSafePoint);
    }
    validate_earned(&r)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
