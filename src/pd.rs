//! The diagram type [`PdCode`] (a planar diagram code with its orientation and crossing signs)
//! and the oriented crossing [`Roles`].
//!
//! Design point C2 (`PLAN.md`). The rules of a PD code are on [`PdCode::new`]. A diagram is
//! `Copy` and needs no allocation; edits ([`PdCode::switched`], [`PdCode::smoothed`]) give a
//! new value.

use crate::error::{Error, invalid};

/// The most crossings that a [`PdCode`] holds.
pub const MAX_CROSSINGS: usize = 64;

const MAX_EDGES: usize = 2 * MAX_CROSSINGS;
const NONE: u16 = u16::MAX;

/// One oriented crossing: its four edges by role, and its sign.
///
/// The over strand goes from `over_in` to `over_out`, the under strand from `under_in` to
/// `under_out`. The crossing is positive when, seen from above, the over strand turns
/// counterclockwise onto the under strand (the right-hand rule: the cross product of the
/// over direction and the under direction points up).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Roles {
    /// The incoming under edge (position `a` of the PD tuple).
    pub under_in: u8,
    /// The outgoing under edge (position `c`).
    pub under_out: u8,
    /// The incoming over edge (position `d` when positive, `b` when negative).
    pub over_in: u8,
    /// The outgoing over edge (position `b` when positive, `d` when negative).
    pub over_out: u8,
    /// True for a positive crossing (sign +1).
    pub positive: bool,
}

impl Roles {
    /// The PD tuple `[a, b, c, d]`: `[under_in, over_out, under_out, over_in]` when positive,
    /// `[under_in, over_in, under_out, over_out]` when negative.
    ///
    /// # Usage
    ///
    /// Use to write one oriented crossing as a PD tuple; the labels are not checked.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Roles;
    /// let r = Roles { under_in: 1, under_out: 2, over_in: 3, over_out: 4, positive: true };
    /// assert_eq!(r.tuple(), [1, 4, 2, 3]);
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::PdCode::from_oriented`] builds a diagram from roles.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#rolestuple`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn tuple(&self) -> [u8; 4] {
        if self.positive {
            [self.under_in, self.over_out, self.under_out, self.over_in]
        } else {
            [self.under_in, self.over_in, self.under_out, self.over_out]
        }
    }

    /// The crossing change: the over strand goes under, and the sign changes.
    ///
    /// # Usage
    ///
    /// Use to change one oriented crossing; two changes give the first value again.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::Roles;
    /// let r = Roles { under_in: 1, under_out: 2, over_in: 3, over_out: 4, positive: true };
    /// assert_eq!(r.switched().under_in, 3);
    /// assert!(!r.switched().positive);
    /// assert_eq!(r.switched().switched(), r);
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::PdCode::switched`] changes a crossing of a whole diagram.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#rolesswitched`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn switched(&self) -> Self {
        Self {
            under_in: self.over_in,
            under_out: self.over_out,
            over_in: self.under_in,
            over_out: self.under_out,
            positive: !self.positive,
        }
    }
}

/// An oriented knot or link diagram given by a PD code of at most [`MAX_CROSSINGS`]
/// crossings.
///
/// Each crossing is `[a, b, c, d]`: the edge labels around it, counterclockwise, from the
/// incoming under edge `a`; `c` is the outgoing under edge. The labels are `1..=2n` for `n`
/// crossings. Along each component the labels are consecutive and grow in the direction of
/// the orientation (after the largest label of a component comes its smallest). A crossing is
/// positive when its over strand goes from `d` to `b`. The code with no crossing is the
/// unknot. The components are numbered from 0 in the order of their smallest labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdCode {
    crossings: [[u8; 4]; MAX_CROSSINGS],
    count: usize,
    positive: u64,
    starts: u128,
}

type Occ = [[u16; 2]; MAX_EDGES + 1];

fn bad(reason: &'static str) -> Error {
    invalid("crossings", reason)
}

fn dart(x: usize, p: usize) -> u16 {
    u16::try_from(4 * x + p).unwrap_or(NONE)
}

fn label_at(cr: &[[u8; 4]], d: u16) -> usize {
    let (x, p) = (usize::from(d / 4), usize::from(d % 4));
    cr.get(x)
        .and_then(|t| t.get(p))
        .map_or(0, |e| usize::from(*e))
}

fn other(occ: &Occ, e: usize, d: u16) -> u16 {
    match occ.get(e) {
        Some([a, b]) if *a == d => *b,
        Some([a, _]) => *a,
        None => NONE,
    }
}

/// The two occurrences (darts) of each label; checks the label range and the count.
fn occurrences(cr: &[[u8; 4]]) -> Result<Occ, Error> {
    let edges = 2 * cr.len();
    let mut occ: Occ = [[NONE; 2]; MAX_EDGES + 1];
    for (x, t) in cr.iter().enumerate() {
        for (p, e) in t.iter().enumerate() {
            let e = usize::from(*e);
            if e == 0 || e > edges {
                return Err(bad("a label is outside 1..=2n"));
            }
            match occ.get_mut(e) {
                Some([a, _]) if *a == NONE => *a = dart(x, p),
                Some([_, b]) if *b == NONE => *b = dart(x, p),
                _ => return Err(bad("a label appears more than twice")),
            }
        }
    }
    let missing = occ.iter().skip(1).take(edges).any(|[_, b]| *b == NONE);
    if missing {
        return Err(bad("a label appears once"));
    }
    Ok(occ)
}

/// The number of faces of the rotation system.
fn faces(cr: &[[u8; 4]], occ: &Occ) -> usize {
    let mut seen = [false; 4 * MAX_CROSSINGS];
    let mut count = 0;
    for d0 in 0..4 * cr.len() {
        if seen.get(d0).copied().unwrap_or(true) {
            continue;
        }
        count += 1;
        let mut d = u16::try_from(d0).unwrap_or(NONE);
        while let Some(s) = seen.get_mut(usize::from(d)) {
            if *s {
                break;
            }
            *s = true;
            let o = other(occ, label_at(cr, d), d);
            d = (o / 4) * 4 + (o % 4 + 1) % 4;
        }
    }
    count
}

/// The number of connected pieces of the diagram graph (union-find on the crossings).
fn pieces(cr: &[[u8; 4]], occ: &Occ) -> usize {
    let mut parent = [0_u8; MAX_CROSSINGS];
    for (i, p) in parent.iter_mut().enumerate() {
        *p = u8::try_from(i).unwrap_or(0);
    }
    let find = |parent: &[u8; MAX_CROSSINGS], mut a: usize| {
        while let Some(&p) = parent.get(a) {
            if usize::from(p) == a {
                break;
            }
            a = usize::from(p);
        }
        a
    };
    for [a, b] in occ.iter().skip(1).take(2 * cr.len()) {
        let (ra, rb) = (
            find(&parent, usize::from(*a / 4)),
            find(&parent, usize::from(*b / 4)),
        );
        if let Some(p) = parent.get_mut(ra) {
            *p = u8::try_from(rb).unwrap_or(0);
        }
    }
    (0..cr.len()).filter(|x| find(&parent, *x) == *x).count()
}

/// The number of edges of the component walked from edge `m` with its head at `h0`, when that
/// direction follows the label rule and the under passes; `None` when it does not.
fn direction(cr: &[[u8; 4]], occ: &Occ, m: usize, h0: u16) -> Result<Option<usize>, Error> {
    let (mut e, mut h, mut k) = (m, h0, 1);
    loop {
        let tail = other(occ, e, h);
        if h % 4 == 2 || tail % 4 == 0 {
            return Ok(None);
        }
        let next_tail = (h / 4) * 4 + (h % 4 + 2) % 4;
        let e2 = label_at(cr, next_tail);
        let h2 = other(occ, e2, next_tail);
        if e2 == m {
            if k == 1 {
                return Err(bad("a component has one edge"));
            }
            return Ok((h2 == h0).then_some(k));
        }
        if e2 != e + 1 || k > 2 * cr.len() {
            return Ok(None);
        }
        (e, h, k) = (e2, h2, k + 1);
    }
}

/// Sets the head dart of each edge of the component of `m` (head of `m` at `h0`).
fn assign(cr: &[[u8; 4]], occ: &Occ, head: &mut [u16; MAX_EDGES + 1], m: usize, h0: u16) {
    let (mut e, mut h) = (m, h0);
    while let Some(slot) = head.get_mut(e) {
        if *slot != NONE {
            break;
        }
        *slot = h;
        let next_tail = (h / 4) * 4 + (h % 4 + 2) % 4;
        e = label_at(cr, next_tail);
        h = other(occ, e, next_tail);
    }
}

/// The head dart of every edge and the component start bits, by the orientation rules.
fn orient(cr: &[[u8; 4]], occ: &Occ) -> Result<([u16; MAX_EDGES + 1], u128), Error> {
    let mut head = [NONE; MAX_EDGES + 1];
    let mut starts = 0_u128;
    for m in 1..=2 * cr.len() {
        if head.get(m).is_none_or(|h| *h != NONE) {
            continue;
        }
        starts |= 1 << (m - 1);
        let [o1, o2] = occ.get(m).copied().unwrap_or([NONE; 2]);
        match (direction(cr, occ, m, o1)?, direction(cr, occ, m, o2)?) {
            (Some(_), None) => assign(cr, occ, &mut head, m, o1),
            (None, Some(_)) => assign(cr, occ, &mut head, m, o2),
            _ => {
                return Err(bad(
                    "the orientation of a component is not defined by the labels and the under passes",
                ));
            }
        }
    }
    Ok((head, starts))
}

/// Checks that the rotation system is planar: faces = n + 2 * pieces.
fn check_planar(cr: &[[u8; 4]], occ: &Occ) -> bool {
    cr.is_empty() || faces(cr, occ) == cr.len() + 2 * pieces(cr, occ)
}

impl PdCode {
    /// The unknot: the code with no crossing.
    ///
    /// # Usage
    ///
    /// Use for the diagram of one circle without crossings.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::unknot();
    /// assert_eq!(pd.crossing_count(), 0);
    /// assert_eq!(pd.component_count(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] checks a PD code with crossings.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodeunknot`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn unknot() -> Self {
        Self {
            crossings: [[0; 4]; MAX_CROSSINGS],
            count: 0,
            positive: 0,
            starts: 0,
        }
    }

    /// Builds a PD code from a list of crossings. You need it as the first step for most functions
    /// above.
    ///
    /// Checks a PD code and finds its orientation and crossing signs.
    ///
    /// Rules: at most [`MAX_CROSSINGS`] crossings; each label of `1..=2n` appears exactly
    /// twice; the code is planar (the faces of its rotation system number `n + 2k` for `k`
    /// connected pieces); in each component the labels are consecutive and grow along exactly
    /// one direction, in which every under pass goes from `a` to `c`. A component of two
    /// edges with no under pass has no defined orientation and is refused (give such a
    /// diagram with [`PdCode::from_oriented`]).
    ///
    /// # Usage
    ///
    /// Use for caller-supplied PD tuples with at most 64 crossings and labels `1..=2n`.
    /// Each label must occur twice; labels must define a unique orientation as described above.
    /// The empty slice denotes one unknot, not an empty link.
    /// Use [`Self::from_oriented`] if edge ids are arbitrary or orientation is explicit.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`crossings`) for more than 64 crossings, a label outside
    /// `1..=2n`, a label not appearing exactly twice, or a nonplanar code.
    /// It also rejects a one-edge component, nonconsecutive component labels, or labels and
    /// under passes that do not define exactly one orientation for each component.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// assert_eq!(pd.crossing_count(), 1);
    /// ```
    ///
    /// # How it fits
    ///
    /// Use it when your data already has PD labels. Use
    /// [`PdCode::from_oriented`](crate::PdCode::from_oriented) when you know the direction of each
    /// strand. The result goes into every function above, for example [`writhe`](crate::writhe) and
    /// [`jones_polynomial`](crate::jones_polynomial); a braid gives a diagram through
    /// [`braid_closure`](crate::braid_closure). Read more on Wikipedia: [Knot
    /// theory](https://en.wikipedia.org/wiki/Knot_theory).
    ///
    /// # See also
    ///
    /// [`Self::from_oriented`] accepts explicit strand roles;
    /// [`Self::crossings`] returns the checked tuples.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodenew`; kind algorithm.
    /// - Note: No source is named. The planarity test counts the faces of the rotation system and compares with n + 2k; this is Euler's formula, which the row does not derive.
    /// - Gap: no source named; the planarity test by Euler formula is not derived.
    pub fn new(crossings: &[[u8; 4]]) -> Result<Self, Error> {
        if crossings.len() > MAX_CROSSINGS {
            return Err(bad("more than MAX_CROSSINGS crossings"));
        }
        let occ = occurrences(crossings)?;
        if !check_planar(crossings, &occ) {
            return Err(bad("the diagram is not planar"));
        }
        let (head, starts) = orient(crossings, &occ)?;
        let mut pd = Self::unknot();
        for (x, (slot, t)) in pd.crossings.iter_mut().zip(crossings).enumerate() {
            *slot = *t;
            let [_, _, _, d] = *t;
            if head.get(usize::from(d)) == Some(&dart(x, 3)) {
                pd.positive |= 1 << x;
            }
        }
        pd.count = crossings.len();
        pd.starts = starts;
        Ok(pd)
    }

    /// Builds a PD code when you already know the direction of each strand. You need it when your
    /// data has the role of each strand.
    ///
    /// Builds a diagram from oriented crossings with any edge ids `1..=255`, and gives it the
    /// labels of the crate: the components in the order of their smallest id, each labelled
    /// from its smallest id along the orientation, from 1 up.
    ///
    /// # Usage
    ///
    /// Use for at most 64 oriented crossings with nonzero edge ids in `1..=255`.
    /// Every id must occur once incoming and once outgoing; crossing signs select tuple positions.
    /// Ids need not be consecutive: the result is relabelled. Empty input denotes one unknot.
    /// Use [`Self::new`] when the tuples already encode their orientation.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`roles`) for more than 64 crossings, a zero id,
    /// an id not occurring once incoming and once outgoing, or a nonplanar result.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// use ricemath_knots::Roles;
    /// let crossing = Roles {
    ///     under_in: 10, under_out: 20, over_in: 20, over_out: 10, positive: true,
    /// };
    /// let pd = PdCode::from_oriented(&[crossing]).unwrap();
    /// assert_eq!(pd.crossings(), &[[1, 1, 2, 2]]);
    /// ```
    ///
    /// # How it fits
    ///
    /// It is the oriented form of [`PdCode::new`](crate::PdCode::new).
    /// [`braid_closure`](crate::braid_closure) uses it to make the diagram of a braid.
    ///
    /// # See also
    ///
    /// [`Self::new`] infers orientation from PD labels;
    /// [`Self::roles`] retrieves the relabelled oriented crossing.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodefrom_oriented`; kind algorithm.
    /// - Note: No source is named. The planarity test is the one of `PdCode::new`.
    /// - Gap: no source named; the planarity test is the one of `PdCode::new`.
    pub fn from_oriented(roles: &[Roles]) -> Result<Self, Error> {
        let bad_roles = |r| invalid("roles", r);
        if roles.len() > MAX_CROSSINGS {
            return Err(bad_roles("more than MAX_CROSSINGS crossings"));
        }
        let next = successors(roles)
            .ok_or_else(|| bad_roles("each id must be nonzero, once incoming and once outgoing"))?;
        let (new, starts) = relabel(&next);
        let mut pd = Self::unknot();
        for (x, (slot, r)) in pd.crossings.iter_mut().zip(roles).enumerate() {
            let map = |e: u8| new.get(usize::from(e)).copied().unwrap_or(0);
            let relabelled = Roles {
                under_in: map(r.under_in),
                under_out: map(r.under_out),
                over_in: map(r.over_in),
                over_out: map(r.over_out),
                positive: r.positive,
            };
            *slot = relabelled.tuple();
            if r.positive {
                pd.positive |= 1 << x;
            }
        }
        pd.count = roles.len();
        pd.starts = starts;
        let occ = occurrences(pd.crossings()).map_err(|_| bad_roles("labels"))?;
        if !check_planar(pd.crossings(), &occ) {
            return Err(bad_roles("the diagram is not planar"));
        }
        Ok(pd)
    }

    /// The crossings `[a, b, c, d]`.
    ///
    /// # Usage
    ///
    /// Use to borrow the `n` PD tuples, where `n` is in `0..=64`, with edge labels `1..=2n`.
    /// Tuple positions are geometric positions, not all incoming/outgoing strand roles;
    /// use [`Self::roles`] for that interpretation. The unknot has an empty slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// assert_eq!(pd.crossings(), &[[1, 1, 2, 2]]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::roles`] returns oriented strands and a sign;
    /// [`Self::crossing_count`] gives the slice length.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcode-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn crossings(&self) -> &[[u8; 4]] {
        self.crossings.get(..self.count).unwrap_or(&[])
    }

    /// The number of crossings `n`.
    ///
    /// # Usage
    ///
    /// Use as the upper bound of the zero-based crossing indices.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
    /// assert_eq!(pd.crossing_count(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::crossings`] gives the tuples; [`Self::edge_count`] counts the edges.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcode-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn crossing_count(&self) -> usize {
        self.count
    }

    /// The number of edges, `2n`.
    ///
    /// # Usage
    ///
    /// Use as the largest edge label of the diagram (0 for the code with no crossing).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
    /// assert_eq!(pd.edge_count(), 4);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::crossing_count`] counts the crossings; [`Self::next_edge`] follows an edge.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcode-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub const fn edge_count(&self) -> usize {
        2 * self.count
    }

    /// The number of components (1 for the code with no crossing).
    ///
    /// # Usage
    ///
    /// Use to count the oriented components of any valid diagram (at most 64 crossings).
    /// The empty code represents one unknot, so its count is one.
    /// Use [`crate::seifert_circle_count`] for the circles after smoothing instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]]).unwrap();
    /// assert_eq!(pd.component_count(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::component_of`] identifies an edge's component;
    /// [`crate::linking_number`] measures linking between distinct components.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcode-accessors`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn component_count(&self) -> usize {
        if self.count == 0 {
            1
        } else {
            usize::try_from(self.starts.count_ones()).unwrap_or(0)
        }
    }

    /// The component (from 0) of the edge `edge`; `None` outside `1..=2n`.
    ///
    /// # Usage
    ///
    /// Use to assign an edge label in `1..=2n` to its zero-based component.
    /// Component order follows smallest labels; edge labels themselves start at one.
    /// Use [`Self::component_count`] when only the total is needed.
    /// The unknot has one component but no valid edge label.
    ///
    /// # Errors
    ///
    /// Returns `None` for `edge == 0` or `edge > 2n`, including every edge of the empty code.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// assert_eq!(pd.component_of(1), Some(0));
    /// assert_eq!(pd.component_of(0), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::component_count`] bounds returned indices;
    /// [`Self::next_edge`] follows the same component's orientation.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodecomponent_of`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn component_of(&self, edge: u8) -> Option<usize> {
        let e = u32::from(edge);
        if e == 0 || usize::from(edge) > self.edge_count() {
            return None;
        }
        let below = self.starts & (u128::MAX >> (128 - e));
        usize::try_from(below.count_ones()).ok()?.checked_sub(1)
    }

    /// The edge after `edge` along the orientation; `None` outside `1..=2n`.
    ///
    /// # Usage
    ///
    /// Use to walk a component from an edge label in `1..=2n` along its orientation.
    /// The final label wraps to that component's first label, not to the next component.
    /// Use [`Self::roles`] for the strands at a crossing instead.
    /// The unknot has no edges to walk.
    ///
    /// # Errors
    ///
    /// Returns `None` for `edge == 0` or `edge > 2n`, including every edge of the empty code.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// assert_eq!(pd.next_edge(1), Some(2));
    /// assert_eq!(pd.next_edge(2), Some(1));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::component_of`] identifies the component being walked;
    /// [`Self::edge_count`] gives the largest valid label.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodenext_edge`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn next_edge(&self, edge: u8) -> Option<u8> {
        let e = usize::from(edge);
        if e == 0 || e > self.edge_count() {
            return None;
        }
        let starts_next = e == self.edge_count() || self.starts & (1 << e) != 0;
        if !starts_next {
            return edge.checked_add(1);
        }
        let below = self.starts & (u128::MAX >> (128 - e));
        let first = below.checked_ilog2()?;
        u8::try_from(first + 1).ok()
    }

    /// The oriented crossing `crossing` (from 0); `None` when out of range.
    ///
    /// # Usage
    ///
    /// Use to inspect incoming/outgoing strand labels and sign at a zero-based crossing
    /// index below `n` (at most 64 crossings). Edge labels start at one; crossing indices do not.
    /// Use [`Self::crossings`] for raw tuples or [`Self::sign`] for just the sign.
    ///
    /// # Errors
    ///
    /// Returns `None` when `crossing >= n`, including every index for the empty code.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// let roles = pd.roles(0).unwrap();
    /// assert_eq!(roles.under_in, 1);
    /// assert_eq!(roles.under_out, 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::sign`] returns only the sign;
    /// [`Self::from_oriented`] builds a diagram from strand roles.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcoderoles`; kind definition.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn roles(&self, crossing: usize) -> Option<Roles> {
        let [a, b, c, d] = *self.crossings().get(crossing)?;
        let positive = self.positive & (1 << crossing) != 0;
        let (over_in, over_out) = if positive { (d, b) } else { (b, d) };
        Some(Roles {
            under_in: a,
            under_out: c,
            over_in,
            over_out,
            positive,
        })
    }

    /// The sign (+1 or -1) of the crossing `crossing`; `None` when out of range.
    ///
    /// # Usage
    ///
    /// Use for the sign `+1` or `-1` at a zero-based crossing index below `n`
    /// (at most 64 crossings). Do not pass an edge label as a crossing index.
    /// Use [`crate::writhe`] to sum all signs or [`Self::roles`] to inspect the strands.
    ///
    /// # Errors
    ///
    /// Returns `None` when `crossing >= n`, including every index for the empty code.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// assert_eq!(pd.sign(0), Some(1));
    /// assert_eq!(pd.sign(1), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::writhe`] sums crossing signs;
    /// [`Self::switched`] negates one crossing's sign.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodesign`; kind definition.
    /// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read.
    /// - Complete: the register has no gap for this function.
    #[must_use]
    pub fn sign(&self, crossing: usize) -> Option<i32> {
        self.roles(crossing)
            .map(|r| if r.positive { 1 } else { -1 })
    }

    /// Changes one crossing from over to under. You need it to see what happens when one crossing
    /// changes.
    ///
    /// The diagram with the crossing `crossing` changed (over and under swap; the sign
    /// changes; the labels stay).
    ///
    /// # Usage
    ///
    /// Use to change one crossing at a zero-based index below `n` (at most 64 crossings).
    /// Edge labels and the crossing count stay the same; use [`crate::mirror`] to change all
    /// crossings instead. The empty code has no valid crossing index.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`crossing`) when `crossing >= n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// let changed = pd.switched(0).unwrap();
    /// assert_eq!(changed.sign(0), pd.sign(0).map(|sign| -sign));
    /// ```
    ///
    /// # How it fits
    ///
    /// [`mirror`](crate::mirror) applies it at every crossing.
    /// [`homfly_polynomial`](crate::homfly_polynomial) uses it inside its skein step.
    /// [`PdCode::smoothed`](crate::PdCode::smoothed) is the other move: it removes the crossing.
    /// Read more on Wikipedia: [Unknotting
    /// problem](https://en.wikipedia.org/wiki/Unknotting_problem).
    ///
    /// # See also
    ///
    /// [`crate::mirror`] changes every crossing;
    /// [`Self::smoothed`] removes a crossing by oriented smoothing.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodeswitched`; kind definition.
    /// - Complete: the register has no gap for this function.
    pub fn switched(&self, crossing: usize) -> Result<Self, Error> {
        let r = self
            .roles(crossing)
            .ok_or_else(|| invalid("crossing", "must be below the crossing count"))?;
        let mut pd = *self;
        if let Some(slot) = pd.crossings.get_mut(crossing) {
            *slot = r.switched().tuple();
        }
        pd.positive ^= 1 << crossing;
        Ok(pd)
    }

    /// Removes one crossing by a cut and a reconnect along the direction of the string. You need it
    /// to simplify a diagram step by step.
    ///
    /// The oriented smoothing of the crossing `crossing`: the incoming under edge joins the
    /// outgoing over edge and the incoming over edge joins the outgoing under edge.
    ///
    /// Returns the diagram of the other crossings (labelled as [`PdCode::from_oriented`]
    /// does) and the number of extra circles with no crossing. When no crossing is left, the
    /// diagram is the unknot code and the count is the number of circles less one.
    ///
    /// # Usage
    ///
    /// Use for oriented smoothing at a zero-based crossing index below `n`
    /// (at most 64 crossings). Use [`Self::switched`] to keep the crossing instead.
    /// Retain the returned extra-circle count: the diagram alone omits those circles.
    /// The empty code has no valid crossing index.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`crossing`) when `crossing >= n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_knots::PdCode;
    /// let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    /// let (smoothed, extra) = pd.smoothed(0).unwrap();
    /// assert_eq!(smoothed, PdCode::unknot());
    /// assert_eq!(extra, 1);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`remove_kinks`](crate::remove_kinks) and [`homfly_polynomial`](crate::homfly_polynomial)
    /// use it. [`PdCode::switched`](crate::PdCode::switched) is the other move.
    /// [`seifert_circle_count`](crate::seifert_circle_count) smooths all crossings at once.
    ///
    /// # See also
    ///
    /// [`Self::switched`] changes a crossing without removing it;
    /// [`crate::seifert_circle_count`] counts circles after smoothing all crossings.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/pd.md#pdcodesmoothed`; kind algorithm.
    /// - Freyd, P.; Yetter, D.; Hoste, J.; Lickorish, W. B. R.; et al. (1985). A new polynomial invariant of knots and links. Bulletin of the American Mathematical Society 12(2), 239-246. doi:10.1090/s0273-0979-1985-15361-3 Role: see-also; locator: missing; not read.
    /// - Note: The oriented smoothing is the third term of the skein relation of the cited paper. The code and its loop count are written in the section; the register has no source for them.
    /// - Gap: source not read (read none, locator missing): freyd1985.
    pub fn smoothed(&self, crossing: usize) -> Result<(Self, usize), Error> {
        let r = self
            .roles(crossing)
            .ok_or_else(|| invalid("crossing", "must be below the crossing count"))?;
        let mut rest = [Roles::default(); MAX_CROSSINGS];
        let mut m = 0;
        for x in (0..self.count).filter(|x| *x != crossing) {
            if let (Some(slot), Some(rx)) = (rest.get_mut(m), self.roles(x)) {
                *slot = rx;
                m += 1;
            }
        }
        let rest = rest.get_mut(..m).unwrap_or(&mut []);
        let (mut oi, mut uo) = (r.over_in, r.under_out);
        let mut loops = 0_usize;
        if r.under_in == r.over_out {
            loops += 1;
        } else {
            substitute(rest, r.over_out, r.under_in);
            oi = if oi == r.over_out { r.under_in } else { oi };
            uo = if uo == r.over_out { r.under_in } else { uo };
        }
        if oi == uo {
            loops += 1;
        } else {
            substitute(rest, uo, oi);
        }
        if rest.is_empty() {
            return Ok((Self::unknot(), loops.saturating_sub(1)));
        }
        Ok((Self::from_oriented(rest)?, loops))
    }
}

impl Default for PdCode {
    fn default() -> Self {
        Self::unknot()
    }
}

/// Replaces the edge id `old` by `new` in every crossing.
fn substitute(roles: &mut [Roles], old: u8, new: u8) {
    for r in roles {
        for e in [
            &mut r.under_in,
            &mut r.under_out,
            &mut r.over_in,
            &mut r.over_out,
        ] {
            if *e == old {
                *e = new;
            }
        }
    }
}

/// The successor of each incoming id along its strand, or `None` when an id is 0 or not once
/// incoming and once outgoing.
fn successors(roles: &[Roles]) -> Option<[u8; 256]> {
    let mut next = [0_u8; 256];
    let mut outs = [false; 256];
    for r in roles {
        for (i, o) in [(r.under_in, r.under_out), (r.over_in, r.over_out)] {
            let slot = next.get_mut(usize::from(i))?;
            if i == 0 || o == 0 || *slot != 0 {
                return None;
            }
            *slot = o;
            let seen = outs.get_mut(usize::from(o))?;
            if *seen {
                return None;
            }
            *seen = true;
        }
    }
    let same = next.iter().zip(&outs).all(|(n, o)| (*n != 0) == *o);
    same.then_some(next)
}

/// The new label of each id and the component start bits.
fn relabel(next: &[u8; 256]) -> ([u8; 256], u128) {
    let mut new = [0_u8; 256];
    let mut label = 1_u8;
    let mut starts = 0_u128;
    for id in 1..256 {
        if next.get(id).is_none_or(|n| *n == 0) || new.get(id).is_some_and(|l| *l != 0) {
            continue;
        }
        starts |= 1 << (label - 1);
        let mut e = id;
        while let Some(slot) = new.get_mut(e) {
            if *slot != 0 {
                break;
            }
            *slot = label;
            label = label.saturating_add(1);
            e = usize::from(next.get(e).copied().unwrap_or(0));
        }
    }
    (new, starts)
}

#[cfg(test)]
mod tests {
    use super::{PdCode, Roles};
    use crate::Error;

    const TREFOIL: [[u8; 4]; 3] = [[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]];

    #[test]
    fn trefoil() {
        let pd = PdCode::new(&TREFOIL).unwrap();
        assert_eq!(pd.crossing_count(), 3);
        assert_eq!(pd.component_count(), 1);
        assert_eq!((0..3).map(|x| pd.sign(x).unwrap()).sum::<i32>(), 3);
        assert_eq!(pd.next_edge(6), Some(1));
        assert_eq!(pd.next_edge(2), Some(3));
        assert_eq!(pd.component_of(6), Some(0));
        assert_eq!(pd.component_of(7), None);
        let r = pd.roles(0).unwrap();
        assert_eq!(r.tuple(), TREFOIL[0]);
        assert_eq!(r.switched().switched(), r);
        assert_eq!(PdCode::from_oriented(&[r; 0]).unwrap().crossing_count(), 0);
    }

    #[test]
    fn edits() {
        let pd = PdCode::new(&TREFOIL).unwrap();
        let sw = pd.switched(1).unwrap();
        assert_eq!(sw.sign(1), Some(-1));
        assert_eq!(sw.switched(1).unwrap(), pd);
        let (sm, extra) = pd.smoothed(0).unwrap();
        assert_eq!(
            (sm.crossing_count(), sm.component_count(), extra),
            (2, 2, 0)
        );
        let kink = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
        assert_eq!(kink.sign(0), Some(1));
        assert_eq!(kink.smoothed(0).unwrap(), (PdCode::unknot(), 1));
        assert!(pd.switched(3).is_err() && pd.smoothed(3).is_err());
    }

    #[test]
    fn refusals() {
        let bad = |c: &[[u8; 4]]| {
            matches!(
                PdCode::new(c),
                Err(Error::InvalidInput {
                    name: "crossings",
                    ..
                })
            )
        };
        assert!(bad(&[[1, 2, 3, 4]]));
        assert!(bad(&[[1, 1, 1, 2]]));
        assert!(bad(&[[2, 4, 5, 1], [4, 6, 3, 5], [6, 2, 1, 3]]));
        assert!(bad(&[[0, 1, 1, 2]]));
        let r = Roles {
            under_in: 1,
            under_out: 1,
            over_in: 2,
            over_out: 3,
            positive: true,
        };
        assert!(PdCode::from_oriented(&[r]).is_err());
        assert_eq!(PdCode::default(), PdCode::unknot());
    }
}

#[cfg(test)]
mod mutant_tests {
    use super::{Roles, check_planar, direction, occurrences, successors};

    #[test]
    fn crossing_rotation_can_be_nonplanar() {
        // Alternating endpoints on one vertex give one face, rather than three.
        let cr = [[1, 2, 1, 2]];
        let occ = occurrences(&cr).unwrap();
        assert!(!check_planar(&cr, &occ));
        assert_eq!(direction(&cr, &occ, 1, 2).unwrap(), None);
    }

    #[test]
    fn direction_rejects_reversed_underpass() {
        // Given two edges, when traversed into an outgoing underpass, then orientation fails.
        let cr = [[1, 2, 2, 1]];
        let occ = occurrences(&cr).unwrap();
        assert_eq!(direction(&cr, &occ, 1, 3).unwrap(), None);
        let cr = [[2, 1, 1, 2]];
        let occ = occurrences(&cr).unwrap();
        assert_eq!(direction(&cr, &occ, 1, 2).unwrap(), None);
    }

    #[test]
    fn face_rotation_and_assignment_wrap_darts() {
        // Given a planar kink, when its darts are walked, then all three faces are counted.
        let cr = [[1, 1, 2, 2]];
        let occ = occurrences(&cr).unwrap();
        assert_eq!(super::faces(&cr, &occ), 3);
        let mut head = [super::NONE; super::MAX_EDGES + 1];
        super::assign(&cr, &occ, &mut head, 1, 0);
        assert_eq!(head.get(1), Some(&0));
        assert_eq!(head.get(2), Some(&3));
    }

    #[test]
    fn zero_incoming_id_is_rejected_before_relabeling() {
        let roles = [Roles {
            under_in: 0,
            under_out: 1,
            over_in: 1,
            over_out: 0,
            positive: true,
        }];
        assert!(successors(&roles).is_none());
    }
}
