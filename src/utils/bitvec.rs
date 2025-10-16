use std::mem::size_of;

pub struct BitVec {
    size: usize,
    data: Vec<usize>,
}

pub trait Operations {
    fn new(size: usize) -> Self;
    fn flip(&mut self, index: usize);
    fn get(&self, index: usize) -> bool;
}

impl Operations for BitVec {
    fn new(size: usize) -> Self {
        let num = (size + size_of::<usize>() * 8 - 1) / (size_of::<usize>() * 8);
        let data: Vec<usize> = vec![0; num];
        BitVec { size, data }
    }

    fn flip(&mut self, index: usize) {
        if index >= self.size {
            panic!("Index out of bounds");
        }
        let ith_byte = index / (size_of::<usize>() * 8);
        let ith_bit = index % (size_of::<usize>() * 8);
        self.data[ith_byte] ^= 1 << ith_bit;
    }

    fn get(&self, index: usize) -> bool {
        if index >= self.size {
            panic!("Index out of bounds");
        }
        let ith_byte = index / (size_of::<usize>() * 8);
        let ith_bit = index % (size_of::<usize>() * 8);
        self.data[ith_byte] & (1 << ith_bit) != 0
    }
}

impl From<Vec<bool>> for BitVec {
    fn from(value: Vec<bool>) -> Self {
        let size = value.len();
        let num = (size + size_of::<usize>() * 8 - 1) / (size_of::<usize>() * 8);
        let mut data: Vec<usize> = vec![0; num];

        for (index, &bit) in value.iter().enumerate() {
            if bit {
                let ith_byte = index / (size_of::<usize>() * 8);
                let ith_bit = index % (size_of::<usize>() * 8);
                data[ith_byte] |= 1 << ith_bit;
            }
        }

        BitVec { size, data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_test() {
        let s10 = BitVec::new(10);
        assert!(s10.size == 10);
        if size_of::<usize>() == 8 {
            assert!(s10.data.len() == 1);
        }
        if size_of::<usize>() == 4 {
            assert!(s10.data.len() == 1);
        }

        let s32 = BitVec::new(32);
        if size_of::<usize>() == 8 {
            assert!(s32.data.len() == 1);
        }
        if size_of::<usize>() == 4 {
            assert!(s32.data.len() == 1);
        }

        let s33 = BitVec::new(33);
        if size_of::<usize>() == 8 {
            assert!(s33.data.len() == 1);
        }
        if size_of::<usize>() == 4 {
            assert!(s33.data.len() == 2);
        }

        let s64 = BitVec::new(64);
        if size_of::<usize>() == 8 {
            assert!(s64.data.len() == 1);
        }
        if size_of::<usize>() == 4 {
            assert!(s64.data.len() == 2);
        }

        let s65 = BitVec::new(65);
        if size_of::<usize>() == 8 {
            assert!(s65.data.len() == 2);
        }
        if size_of::<usize>() == 4 {
            assert!(s65.data.len() == 3);
        }
    }

    #[test]
    fn flip_and_get_test() {
        let mut bv = BitVec::new(8);
        assert!(!bv.get(1));
        assert!(!bv.get(2));
        assert!(!bv.get(3));
        assert!(!bv.get(4));
        assert!(!bv.get(5));
        assert!(!bv.get(6));
        assert!(!bv.get(7));
        bv.flip(3);
        assert!(!bv.get(1));
        assert!(!bv.get(2));
        assert!(bv.get(3));
        assert!(!bv.get(4));
        assert!(!bv.get(5));
        assert!(!bv.get(6));
        assert!(!bv.get(7));
        bv.flip(3);
        bv.flip(7);
        assert!(!bv.get(1));
        assert!(!bv.get(2));
        assert!(!bv.get(3));
        assert!(!bv.get(4));
        assert!(!bv.get(5));
        assert!(!bv.get(6));
        assert!(bv.get(7));
        bv.flip(3);
        bv.flip(5);
        assert!(!bv.get(1));
        assert!(!bv.get(2));
        assert!(bv.get(3));
        assert!(!bv.get(4));
        assert!(bv.get(5));
        assert!(!bv.get(6));
        assert!(bv.get(7));
    }

    #[test]
    #[should_panic(expected = "Index out of bounds")]
    fn flip_out_of_bounds_test1() {
        let mut bv = BitVec::new(8);
        bv.flip(10);
    }
    #[test]
    #[should_panic(expected = "Index out of bounds")]
    fn flip_out_of_bounds_test2() {
        let mut bv = BitVec::new(100);
        bv.flip(150);
    }

    #[test]
    #[should_panic(expected = "Index out of bounds")]
    fn get_out_of_bounds_test1() {
        let bv = BitVec::new(8);
        bv.get(10);
    }
    #[test]
    #[should_panic(expected = "Index out of bounds")]
    fn get_out_of_bounds_test2() {
        let bv = BitVec::new(100);
        bv.get(150);
    }

    #[test]
    fn from_vec_bool_test() {
        let v1 = vec![true, false, true, true, false, false, false, true];
        let bv1: BitVec = v1.clone().into();
        for i in 0..v1.len() {
            assert_eq!(bv1.get(i), v1[i]);
        }
        let v2 = vec![
            false, true, false, false, true, true, true, false, true, false, true, true, true,
            false, true, true, false, true, false, true, true, false, true, true, false, true,
        ];
        let bv2: BitVec = v2.clone().into();
        for i in 0..v2.len() {
            assert_eq!(bv2.get(i), v2[i]);
        }
    }
}
