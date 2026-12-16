use std::{collections::BTreeSet, ops::RangeInclusive};

pub struct SkippingIter<'a> {
    candidates: RangeInclusive<i32>,
    inner: &'a BTreeSet<i32>,
}

impl<'a> SkippingIter<'a> {
    pub fn new(inner: &'a BTreeSet<i32>) -> Self {
        Self {
            candidates: 1..=i32::MAX,
            inner,
        }
    }
}

impl<'a> Iterator for SkippingIter<'a> {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        let used = self.inner;
        self.candidates.find(|id| !used.contains(id))
    }
}

pub(crate) fn stats_description(lower_users: u32, total_users: u32) -> String {
    let percent = f64::from(lower_users + 1) * 100.0 / f64::from(total_users);
    format!("击败了 {percent:.2}% 的群友")
}

#[test]
fn test_stats_description() {
    assert_eq!(stats_description(0, 3), "击败了 33.33% 的群友");
    assert_eq!(stats_description(1, 3), "击败了 66.67% 的群友");
}

#[test]
fn test_skipping_iter() {
    let existing = BTreeSet::from([2, 4, 5, 7]);
    let mut iter = SkippingIter::new(&existing);

    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(3));
    assert_eq!(iter.next(), Some(6));
    assert_eq!(iter.next(), Some(8));
    assert_eq!(iter.next(), Some(9));
    assert_eq!(iter.next(), Some(10));
}

#[test]
fn test_skipping_iter_by_mut() {
    let existing = BTreeSet::from([2, 4, 5, 7]);
    let mut iter = SkippingIter::new(&existing);
    let iter_mut = iter.by_ref();

    assert_eq!(iter_mut.next(), Some(1));
    assert_eq!(iter_mut.next(), Some(3));
    assert_eq!(iter.next(), Some(6));
    assert_eq!(iter.next(), Some(8));
    assert_eq!(iter.next(), Some(9));
    assert_eq!(iter.next(), Some(10));
}

#[test]
fn test_skipping_iter_long_prefix() {
    let existing = (1..=100_000).collect();
    let mut iter = SkippingIter::new(&existing);

    assert_eq!(iter.next(), Some(100_001));
    assert_eq!(iter.next(), Some(100_002));
}

#[test]
fn test_skipping_iter_exhaustion() {
    for (existing, last) in [
        (BTreeSet::new(), Some(i32::MAX)),
        (BTreeSet::from([i32::MAX]), None),
    ] {
        let mut iter = SkippingIter {
            candidates: i32::MAX - 1..=i32::MAX,
            inner: &existing,
        };

        assert_eq!(iter.next(), Some(i32::MAX - 1));
        assert_eq!(iter.next(), last);
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }
}
