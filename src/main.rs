#![allow(unused_imports)]

fn main() {

}

#[allow(dead_code)]
mod segment_tree {
    use std::ops::{Bound, Index, RangeBounds};

    pub trait Monoid {
        type S: Clone;

        fn identity() -> Self::S;

        fn op(a: &Self::S, b: &Self::S) -> Self::S;
    }

    pub struct Sum;
    impl Monoid for Sum {
        type S = i64;

        fn identity() -> Self::S {
            0
        }

        fn op(a: &Self::S, b: &Self::S) -> Self::S {
            *a + *b
        }
    }

    pub struct Product;
    impl Monoid for Product {
        type S = i64;

        fn identity() -> Self::S {
            1
        }

        fn op(a: &Self::S, b: &Self::S) -> Self::S {
            *a * *b
        }
    }

    pub struct Max;
    impl Monoid for Max{
        type S = i64;

        fn identity() -> Self::S {
            i64::MIN
        }

        fn op(a: &Self::S, b: &Self::S) -> Self::S {
            (*a).max(*b)
        }
    }

    pub struct Min;
    impl Monoid for Min{
        type S = i64;

        fn identity() -> Self::S {
            i64::MAX
        }

        fn op(a: &Self::S, b: &Self::S) -> Self::S {
            (*a).min(*b)
        }
    }

    pub struct Concat;
    impl Monoid for Concat{
        type S = String;

        fn identity() -> Self::S {
            String::new()
        }

        fn op(a: &Self::S, b: &Self::S) -> Self::S {
            a.clone() + b
        }
    }

    #[derive(Debug)]
    pub struct SegmentTree<M: Monoid> {
        n: usize,
        size: usize,
        data: Vec<M::S>,
    }

    impl<M: Monoid> SegmentTree<M> {
        pub fn new(n: usize) -> Self {
            let size = n.next_power_of_two();
            
            Self {
                n,
                size,
                data: vec![M::identity(); 2*size],
            }
        }

        fn pull(&mut self, i: usize){
            self.data[i] = M::op(&self.data[2 * i], &self.data[2 * i + 1]);
        }
        
        pub fn from_slice(a: &[M::S]) -> Self {
            let mut seg = Self::new(a.len());
            
            for (i, x) in a.iter().enumerate() {
                seg.data[seg.size + i] = x.clone();
            }
            
            for i in (1..seg.size).rev() {
                seg.pull(i);
            }
            
            seg
        }
        
        pub fn update(&mut self, index: usize, value: M::S) {
            assert!(index < self.n);
            
            let mut i = self.size + index;
            self.data[i] = value;
            
            while i > 1{
                i /= 2;
                self.pull(i);
            }
        }
        
        pub fn query<R: RangeBounds<usize>>(&self, range: R) -> M::S {
            let start = match range.start_bound() {
                Bound::Included(&x) => x,
                Bound::Excluded(&x) => x.checked_add(1).expect("range overflow"),
                Bound::Unbounded => 0,
            };

            let end = match range.end_bound() {
                Bound::Included(&x) => x.checked_add(1).expect("range overflow"),
                Bound::Excluded(&x) => x,
                Bound::Unbounded => self.n,
                
            };

            assert!(start <= end);
            assert!(end <= self.n);
            
            let mut l = self.size + start;
            let mut r = self.size + end;

            let mut left = M::identity();
            let mut right = M::identity();

            while l < r {
                if l % 2 == 1 {
                    left = M::op(&left, &self.data[l]);
                    l += 1;
                }

                if r % 2 == 1{
                    r -= 1;
                    right = M::op(&self.data[r], &right);
                }

                l /= 2;
                r /= 2;
            }

            M::op(&left, &right)
        }

        fn descend_right<F>(
            &self,
            mut i: usize,
            mut acc: M::S,
            f: &F,
        ) -> usize
        where
            F: Fn(&M::S) -> bool,
        {
            while i < self.size {
                let x = M::op(&acc, &self.data[2 * i]);

                if f(&x) {
                    acc = x;
                    i = 2 * i + 1;
                } else {
                    i *= 2;
                }
            }

            i - self.size
        }
        
        fn descend_left<F>(
            &self,
            mut i: usize,
            mut acc: M::S,
            f: &F,
        ) -> usize
        where 
            F: Fn(&M::S) -> bool,
        {
            while i < self.size {
                let x = M::op( &self.data[2 * i + 1], &acc);

                if f(&x) {
                    acc = x;
                    i = 2 * i;
                } else {
                    i = 2 * i + 1;
                }
            }

            i - self.size + 1
        }

        pub fn max_right<F>(&self, l: usize, f: F) -> usize 
        where F: Fn(&M::S) -> bool 
        {
            assert!(l <= self.n);
            assert!(f(&M::identity()));

            if l == self.n {
                return self.n;
            }

            let mut i = self.size + l;
            let mut acc = M::identity();
            
            loop {
                while i % 2 == 0 {
                    i /= 2;
                }

                let x = M::op(&acc, &self.data[i]);

                if f(&x) == false {
                    return self.descend_right(i, acc, &f);
                }

                acc = x;

                i += 1;

                if i.is_power_of_two() {
                    return self.n;
                }
            }
        }

        pub fn min_left<F>(&self, r: usize, f: F) -> usize
        where
            F: Fn(&M::S) -> bool,
        {
            assert!(r <= self.n);
            assert!(f(&M::identity()));

            if r == 0 {
                return 0;
            }

            let mut i = self.size + r;
            let mut acc = M::identity();

            loop {
                i -= 1;

                while i > 1 && i % 2 == 1 {
                    i /= 2;
                }

                let x = M::op(&self.data[i], &acc);

                if !f(&x) {
                    return self.descend_left(i, acc, &f);
                }

                acc = x;

                if i.is_power_of_two() {
                    return 0;
                }
            }
        }

        
    }

    impl<M: Monoid> Index<usize> for SegmentTree<M>{
        type Output = M::S;

        fn index(&self, index: usize) -> &Self::Output {
            assert!(index < self.n);

            &self.data[self.size + index]
        }
    }

    impl<M: Monoid> SegmentTree<M> {
        pub fn len(&self) -> usize {
            self.n
        }

        pub fn is_empty(&self) -> bool {
            self.n == 0
        }

        pub fn all_prod(&self) -> &M::S {
            &self.data[1]
        }
    }
}
