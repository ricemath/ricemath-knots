//! The mirror image, the Seifert circles and the alternating test.
//!
//! Status: implemented. Spec `spec/moves.yaml`.
//!
//! - `mirror`: every crossing changed ([`PdCode::switched`] for each crossing); the labels stay.
//! - `seifert_circle_count`: the circles of the oriented smoothing of every crossing.
//!   Union-find on the labels `1..=2n`, joining `under_in` with `over_out` and `over_in` with
//!   `under_out` at each crossing ([`PdCode::roles`]); the number of classes. The unknot code
//!   gives 1.
//! - `is_alternating`: true when every edge has one end at an under position (`a` or `c`) and
//!   the other end at an over position (`b` or `d`). The unknot code gives true.
//! - `kink_count`: the crossings that are Reidemeister I kinks: `under_out == over_in` or
//!   `over_out == under_in` ([`PdCode::roles`]).
//! - `remove_kinks`: smooths the first kink with [`PdCode::smoothed`] until none is left, and
//!   returns the diagram and its crossing-free circles.

use crate::error::Error;
use crate::pd::{MAX_CROSSINGS, PdCode};

/// The largest edge label a diagram can use (`2 * MAX_CROSSINGS`).
const MAX_LABEL: usize = 2 * MAX_CROSSINGS;

/// Gives you the mirror image of a diagram. You need it to test if a knot is the same as its
/// mirror image.
///
/// The mirror image of `pd`: every crossing changed, and the labels stay.
///
/// Each crossing is the result of [`PdCode::switched`]. Any [`PdCode`] is accepted, including
/// the unknot code, which is its own mirror.
///
/// # Usage
///
/// Use to change every crossing of any valid diagram (at most 64 crossings).
/// Use [`PdCode::switched`] to change just one zero-based crossing instead.
/// The operation keeps edge labels and orientation; it does not reverse a component.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, mirror};
/// let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap();
/// let image = mirror(&trefoil);
/// assert_eq!(image.crossings(), &[[1, 4, 2, 5], [5, 2, 6, 3], [3, 6, 4, 1]]);
/// assert_eq!(ricemath_knots::writhe(&image), -3);
/// ```
///
/// # How it fits
///
/// It does the same as [`PdCode::switched`](crate::PdCode::switched) at every crossing. The
/// [`writhe`](crate::writhe) of the mirror is the negative of the writhe of the diagram. Read
/// more on Wikipedia: [Chirality
/// (mathematics)](https://en.wikipedia.org/wiki/Chirality_%28mathematics%29).
///
/// # See also
///
/// [`PdCode::switched`] changes one crossing;
/// [`crate::writhe`] gives the signed sum that mirroring negates.
///
/// # References
///
/// - Method: `docs/methods/moves.md#mirror`; kind definition.
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn mirror(pd: &PdCode) -> PdCode {
    let mut out = *pd;
    for x in 0..out.crossing_count() {
        if let Ok(changed) = out.switched(x) {
            out = changed;
        }
    }
    out
}

/// Tells you how many circles you get when you smooth every crossing along the direction of the
/// string. You need it for questions about the genus and the braid index.
///
/// The number of Seifert circles of `pd`.
///
/// The circles are the components of the oriented smoothing of every crossing: union-find on
/// the labels `1..=2n`, joining `under_in` with `over_out` and `over_in` with `under_out`
/// ([`PdCode::roles`]). Any [`PdCode`] is accepted. The unknot code gives 1.
///
/// # Usage
///
/// Use to count circles after smoothing every crossing of a valid diagram
/// (at most 64 crossings). The empty code gives one circle.
/// These circles need not be the original link components; use
/// [`crate::component_count`] to count those instead.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{BraidWord, braid_closure, seifert_circle_count};
/// let hopf = braid_closure(&BraidWord::new(2, &[1, 1]).unwrap()).unwrap();
/// assert_eq!(seifert_circle_count(&hopf), 2);
/// ```
///
/// # How it fits
///
/// It uses the same smoothing idea as [`PdCode::smoothed`](crate::PdCode::smoothed), but at
/// every crossing at once. [`all_a_state_circles`](crate::all_a_state_circles) and
/// [`all_b_state_circles`](crate::all_b_state_circles) smooth in the other, unoriented way.
/// [`braid_index_lower_bound`](crate::braid_index_lower_bound) gives a bound on the braid index
/// by another route. Read more on Wikipedia: [Seifert
/// surface](https://en.wikipedia.org/wiki/Seifert_surface).
///
/// # See also
///
/// [`PdCode::smoothed`] smooths one crossing and returns the resulting diagram;
/// [`crate::component_count`] counts the original components.
///
/// # References
///
/// - Method: `docs/methods/moves.md#seifert_circle_count`; kind algorithm.
/// - Seifert, H. (1935). Über das Geschlecht von Knoten. Mathematische Annalen 110(1), 571-592. doi:10.1007/bf01448044 Role: algorithm; locator: missing; not read.
/// - Lickorish, W. B. R. (1997). An Introduction to Knot Theory. Graduate Texts in Mathematics. doi:10.1007/978-1-4612-0691-0 Role: see-also; locator: missing; not read.
/// - Note: The spec names the Seifert paper as 'Ueber das Geschlecht von Knoten'; the register title is used here.
/// - Gap: source not read (read none, locator missing): seifert1935, lickorish1997.
#[must_use]
pub fn seifert_circle_count(pd: &PdCode) -> usize {
    let crossings = pd.crossing_count();
    if crossings == 0 {
        return 1;
    }
    let mut parent = [0_u8; MAX_LABEL + 1];
    for (i, slot) in parent.iter_mut().enumerate() {
        *slot = u8::try_from(i).unwrap_or(0);
    }
    for x in 0..crossings {
        if let Some(roles) = pd.roles(x) {
            unite(&mut parent, roles.under_in, roles.over_out);
            unite(&mut parent, roles.over_in, roles.under_out);
        }
    }
    (1..=pd.edge_count())
        .filter(|label| find(&parent, *label) == *label)
        .count()
}

/// Tells you if the string goes over, under, over, under all along each loop. You need it
/// because alternating knots have simpler rules.
///
/// Whether `pd` is alternating.
///
/// True when every edge has one end at an under position (`a` or `c`) and the other end at an
/// over position (`b` or `d`). Any [`PdCode`] is accepted. The unknot code gives true.
///
/// # Usage
///
/// Use to test the given diagram (at most 64 crossings) for alternating under/over passes.
/// The empty unknot code is alternating. This tests the supplied diagram, not whether
/// the same link admits some other alternating diagram.
/// Use [`PdCode::roles`] to inspect individual under/over passes instead.
///
/// # Examples
///
/// ```
/// use ricemath_knots::{PdCode, is_alternating};
/// let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]).unwrap();
/// assert!(is_alternating(&trefoil));
/// assert!(is_alternating(&PdCode::new(&[]).unwrap()));
/// ```
///
/// # How it fits
///
/// It reads the PD code only. A diagram that is not alternating may still show an alternating
/// knot. [`is_plus_adequate`](crate::is_plus_adequate) and
/// [`is_minus_adequate`](crate::is_minus_adequate) are other tests on the quality of a diagram.
/// Read more on Wikipedia: [Alternating knot](https://en.wikipedia.org/wiki/Alternating_knot).
///
/// # See also
///
/// [`PdCode::roles`] exposes the oriented strands of one crossing;
/// [`mirror`] changes all crossings and preserves alternation.
///
/// # References
///
/// - Method: `docs/methods/moves.md#is_alternating`; kind definition.
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn is_alternating(pd: &PdCode) -> bool {
    let mut under = [0_u8; MAX_LABEL + 1];
    let mut over = [0_u8; MAX_LABEL + 1];
    for crossing in pd.crossings() {
        let [a, b, c, d] = *crossing;
        mark(&mut under, a);
        mark(&mut over, b);
        mark(&mut under, c);
        mark(&mut over, d);
    }
    (1..=pd.edge_count())
        .all(|edge| under.get(edge).copied() == Some(1) && over.get(edge).copied() == Some(1))
}

/// The root of `label` in the union-find table `parent`.
fn find(parent: &[u8], mut label: usize) -> usize {
    while let Some(&parent_of) = parent.get(label) {
        if usize::from(parent_of) == label {
            return label;
        }
        label = usize::from(parent_of);
    }
    label
}

/// Joins the classes of the edge labels `left` and `right`.
fn unite(parent: &mut [u8], left: u8, right: u8) {
    let root_left = find(parent, usize::from(left));
    let root_right = find(parent, usize::from(right));
    if let (Ok(root), Some(slot)) = (u8::try_from(root_right), parent.get_mut(root_left)) {
        *slot = root;
    }
}

/// Records one end of the edge `edge`.
fn mark(ends: &mut [u8], edge: u8) {
    if let Some(slot) = ends.get_mut(usize::from(edge)) {
        *slot = slot.saturating_add(1);
    }
}

/// Whether the crossing `x` of `pd` is a Reidemeister I kink.
fn is_kink(pd: &PdCode, x: usize) -> bool {
    pd.roles(x)
        .is_some_and(|r| r.under_out == r.over_in || r.over_out == r.under_in)
}

/// Tells you how many small twists a diagram has. You need it to see if you can make the
/// diagram simpler.
///
/// The number of Reidemeister I kinks of `pd`.
///
/// A kink is a crossing whose roles have `under_out == over_in` or `over_out == under_in`
/// ([`PdCode::roles`]). The unknot code gives 0.
///
/// # Usage
///
/// Use to count the kinks of any valid diagram (at most 64 crossings) before simplifying.
/// Removing one kink can make another crossing a kink, so the count after
/// [`remove_kinks`] can be lower than the number of moves made.
///
/// # Errors
///
/// None: every [`PdCode`] is accepted.
///
/// # Examples
///
/// ```
/// use ricemath_knots::PdCode;
/// use ricemath_knots::moves::kink_count;
/// let kink = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
/// assert_eq!(kink_count(&kink), 1);
/// assert_eq!(kink_count(&PdCode::unknot()), 0);
/// ```
///
/// # How it fits
///
/// Call [`remove_kinks`] to remove them. Use this count to decide whether
/// it is worth it. Read more on Wikipedia: [Reidemeister
/// move](https://en.wikipedia.org/wiki/Reidemeister_move).
///
/// # See also
///
/// [`remove_kinks`] removes them;
/// [`PdCode::roles`] gives the roles that define a kink.
///
/// # References
///
/// - Method: `docs/methods/moves.md#kink_count`; kind definition.
/// - Complete: the register has no gap for this function.
#[must_use]
pub fn kink_count(pd: &PdCode) -> usize {
    (0..pd.crossing_count()).filter(|x| is_kink(pd, *x)).count()
}

/// Removes all small twists from a diagram. You need it as a first step, because a diagram with
/// fewer crossings runs faster in the other functions.
///
/// Removes every Reidemeister I kink of `pd`, one at a time.
///
/// While a kink exists, the first one is smoothed with [`PdCode::smoothed`] (labels as from
/// [`PdCode::from_oriented`]) and one of the circles it closes is dropped, because the move
/// leaves one circle fewer. The result is the diagram and its crossing-free circles, in the
/// convention of [`PdCode::smoothed`]: when no crossing is left, the unknot code and the
/// circles less one. The unknot code gives the unknot code and 0.
///
/// # Usage
///
/// Use as a first simplification: each kink costs the bracket and HOMFLY-PT methods a factor 2.
/// Keep the circle count: the diagram alone omits split circles. A code without kinks
/// comes back unchanged with 0.
///
/// # Errors
///
/// An error of [`PdCode::smoothed`] is passed on.
///
/// # Examples
///
/// ```
/// use ricemath_knots::PdCode;
/// use ricemath_knots::moves::remove_kinks;
/// let kink = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
/// assert_eq!(remove_kinks(&kink).unwrap(), (PdCode::unknot(), 0));
/// ```
///
/// # How it fits
///
/// Call [`kink_count`] to see if there is anything to remove. Then pass the
/// new diagram to [`jones_polynomial`](crate::jones_polynomial) or
/// [`homfly_polynomial`](crate::homfly_polynomial). Removing a kink changes the
/// [`writhe`](crate::writhe). Read more on Wikipedia: [Reidemeister
/// move](https://en.wikipedia.org/wiki/Reidemeister_move).
///
/// # See also
///
/// [`kink_count`] counts the kinks;
/// [`PdCode::smoothed`] is the move used for each kink.
///
/// # References
///
/// - Method: `docs/methods/moves.md#remove_kinks`; kind algorithm.
/// - Note: The spec names Reidemeister, Knotentheorie (1927); it has no entry in works.toml because its publication data were not checked.
/// - Gap: no source named; the spec names Reidemeister 1927, which is not in works.toml.
pub fn remove_kinks(pd: &PdCode) -> Result<(PdCode, usize), Error> {
    let mut current = *pd;
    let mut circles = 0_usize;
    while let Some(x) = (0..current.crossing_count()).find(|x| is_kink(&current, *x)) {
        let (next, extra) = current.smoothed(x)?;
        // The kink loop is dropped; with no crossing left, `extra` is already one less.
        circles += extra.saturating_sub(1);
        current = next;
    }
    Ok((current, circles))
}
