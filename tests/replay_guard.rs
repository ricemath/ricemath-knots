//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept test feeds the helper the fixture values themselves (no function of the crate), so
//! it proves that the fixtures are consistent with the helper, for every function of the plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::{Row, Table};
use ricemath_knots::Error;
use ricemath_knots::diagram::{component_count, writhe};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_off_by_one_value() {
    common::replay_exact("writhe", |r| Ok(common::one(writhe(&r.pd()?) + 1)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_for_an_error_row() {
    common::replay_exact("component_count", |r| {
        Ok(common::one(r.pd().map_or(0, |p| component_count(&p))))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay_exact("kauffman_bracket", |_| {
        Err(Error::InvalidInput {
            name: "crossings",
            reason: "test",
        })
    });
}

type Key = (String, String, String, String);

/// The fixture result of each row, by (function, pd, braid, ints).
struct Oracle {
    map: HashMap<Key, Result<Vec<i128>, String>>,
}

impl Oracle {
    fn new(t: &Table) -> Self {
        let col = |c| t.col(c);
        let (f, p, b, i, e, o) = (
            col("function"),
            col("pd"),
            col("braid"),
            col("ints"),
            col("error"),
            col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let want = if r[e] == "-" {
                Ok(common::exact(&r[o]))
            } else {
                Err(r[e].clone())
            };
            let key = (r[f].clone(), r[p].clone(), r[b].clone(), r[i].clone());
            map.insert(key, want);
        }
        Self { map }
    }

    fn get(&self, function: &str, r: &Row<'_>) -> Result<Vec<i128>, Error> {
        let key = (
            function.to_string(),
            r.pd.to_string(),
            r.braid.to_string(),
            r.ints.to_string(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(x.clone()),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

#[test]
fn helper_accepts_the_oracle() {
    let t = Table::read_file("exact.tsv");
    let oracle = Oracle::new(&t);
    let c = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in names {
        let r = common::replay_exact(&function, |row| oracle.get(&function, row));
        rows += r.rows;
    }
    assert_eq!(rows, t.rows.len());
}
