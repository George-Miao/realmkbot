use std::collections::BTreeSet;

pub struct SkippingIter<'a> {
    curr: i32,
    inner: &'a BTreeSet<i32>,
}

impl<'a> SkippingIter<'a> {
    pub fn new(inner: &'a BTreeSet<i32>) -> Self {
        Self { curr: 1, inner }
    }
}

impl<'a> Iterator for SkippingIter<'a> {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.inner.contains(&self.curr) {
            self.curr += 1;
            self.next()
        } else {
            let ret = self.curr;
            self.curr += 1;
            Some(ret)
        }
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
