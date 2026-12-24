use crate::segment_tree::*;

#[cfg(test)]
mod tests {
use super::segment_tree::*;

    #[test]
    fn test_sum() {
        let a = vec![3, 1, 4, 1, 5];
        let mut seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.query(..), 14);
        assert_eq!(seg.query(1..4), 6);

        seg.update(2, 10);

        assert_eq!(seg[2], 10);
        assert_eq!(seg.query(..), 20);
    }

    #[test]
    fn test_max_right_boundary() {
        let a = vec![1, 2, 3, 4];
        let seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.max_right(4, |&x| x <= 0), 4);
    }

    #[test]
    fn test_empty() {
        let a: Vec<i64> = Vec::new();
        let seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.query(..), 0);
    }

    #[test]
    fn test_single_element() {
        let a = vec![3];
        let mut seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.query(..), 3);
        assert_eq!(seg[0], 3);

        seg.update(0, 5);
        assert_eq!(seg.query(..), 5);
        assert_eq!(seg[0], 5);
    }

    #[test]
    fn test_non_commutative() {
        let a = vec![String::from("Hello"), String::from("World"), String::from("Good"),];
        let seg = SegmentTree::<Concat>::from_slice(&a);

        assert_eq!(seg.query(0..1), String::from("Hello"));
        assert_eq!(seg.query(0..2), String::from("HelloWorld"));
        assert_eq!(seg.query(0..3), String::from("HelloWorldGood"));
        assert_eq!(seg.query(1..3), String::from("WorldGood"));
        assert_eq!(seg[0], String::from("Hello"));
    }

    #[test]
    fn test_binary_search() {
        let mut a: Vec<i64> = Vec::new();
        let seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.max_right(0, |&x| x <= 5), 0);

        a.push(4);
        let seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.max_right(0, |&x| x <= 5), 1);
        assert_eq!(seg.max_right(0, |&x| x <= 3), 0);

        let a = vec![2, 5, 7, 3, 9, 10, -4, 0];
        let seg = SegmentTree::<Sum>::from_slice(&a);

        assert_eq!(seg.max_right(3, |&x| x <= 25), 8);
        assert_eq!(seg.max_right(3, |&x| x < 13), 5);
        assert_eq!(seg.min_left(6, |&x| x <= 25), 3);
        assert_eq!(seg.max_right(3, |&x| x <= 0), 3);
    }

    fn naive_query(a: &[i64], l: usize, r: usize) -> i64 {
        a[l..r].iter().sum()
    }

    fn naive_max_right(a: &[i64], l: usize, k: i64) -> usize {
        let mut sum = 0;

        for i in l..a.len() {
            sum += a[i];

            if sum > k {
                return i;
            }
        }

        a.len()
    }

    fn naive_min_left(a: &[i64], r: usize, k: i64) -> usize {
        let mut sum = 0;

        for i in (0..r).rev() {
            sum += a[i];

            if sum > k {
                return i+1;
            }
        }

        0
    }

    #[test]
    fn test_all_search() {
        let a = vec![2, 5, 7, 3, 9, 10, 4, 0];
        let seg = SegmentTree::<Sum>::from_slice(&a);

        let total: i64 = a.iter().sum();

        for i in 0..=a.len() {
            for k in 0..=total {
                assert_eq!(seg.max_right(i, |&x| x <= k), naive_max_right(&a, i, k));

                assert_eq!(seg.min_left(i, |&x| x <= k), naive_min_left(&a, i, k));
            }
        }
    }

}