use std::collections::HashSet;

fn set_xor_in_place(set1: &mut HashSet<usize>, set2: &HashSet<usize>) {
    for &x in set2 {
        if !set1.insert(x) {
            set1.remove(&x);
        }
    }
}

fn back_sub(mat: &mut Vec<HashSet<usize>>) -> bool {
    let n = mat.len();
    for r in (0..n).rev() {
        let (upper, lower) = mat.split_at_mut(r);
        let pivot_row = &lower[0];
        if pivot_row.contains(&n) && pivot_row.len() == 1 {
            return false;
        }
        upper
            .iter_mut()
            .filter(|s| s.contains(&r))
            .for_each(|s| set_xor_in_place(s, pivot_row));
    }

    true
}

fn forward_elim(mat: &mut Vec<HashSet<usize>>) {
    let n = mat.len();
    for rank_r in 0..n {
        let Some((swap_r, _)) = mat
            .iter()
            .enumerate()
            .skip(rank_r)
            .find(|(_, s)| s.contains(&rank_r))
        else {
            continue;
        };

        mat.swap(rank_r, swap_r);

        let (pivot_block, eliminate_block) = mat.split_at_mut(rank_r + 1);
        let pivot_row = &pivot_block[rank_r];

        eliminate_block
            .iter_mut()
            .filter(|s| s.contains(&rank_r))
            .for_each(|s| set_xor_in_place(s, pivot_row));
    }
}

pub fn f2_gauss(mat: &mut Vec<HashSet<usize>>) -> bool {
    forward_elim(mat);
    if !back_sub(mat) {
        return false;
    }
    true
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn forward_elim_test() {
        let mut mat1 = vec![
            [0, 1, 3, 9].into(),
            [0, 1, 2, 4].into(),
            [1, 2, 5, 9].into(),
            [0, 3, 4, 6].into(),
            [1, 3, 4, 5, 7].into(),
            [2, 4, 5, 8].into(),
            [3, 6, 7, 9].into(),
            [4, 6, 7, 8].into(),
            [5, 7, 8, 9].into(),
        ];
        let mat1_expt = vec![
            [0, 9, 3, 1].into(),
            [9, 2, 5, 1].into(),
            [2, 3, 4, 9].into(),
            [3, 5, 6, 9].into(),
            [8, 4, 6, 7].into(),
            [5, 7].into(),
            [6, 8].into(),
            [7].into(),
            [8, 9].into(),
        ];
        forward_elim(&mut mat1);
        assert_eq!(mat1, mat1_expt);

        let mut mat2 = vec![
            [0, 2, 3, 4].into(),
            [1, 3].into(),
            [3, 4].into(),
            [3, 4].into(),
        ];
        forward_elim(&mut mat2);
    }

    #[test]
    fn back_sub_test() {
        let mut mat1 = vec![
            [0, 9, 3, 1].into(),
            [9, 2, 5, 1].into(),
            [2, 3, 4, 9].into(),
            [3, 5, 6, 9].into(),
            [8, 4, 6, 7].into(),
            [5, 7].into(),
            [6, 8].into(),
            [7].into(),
            [8, 9].into(),
        ];
        let mat1_expt = vec![
            [0, 9].into(),
            [1].into(),
            [2, 9].into(),
            [3].into(),
            [4].into(),
            [5].into(),
            [6, 9].into(),
            [7].into(),
            [8, 9].into(),
        ];
        assert!(back_sub(&mut mat1));
        assert_eq!(mat1, mat1_expt);

        #[rustfmt::skip]
        let mut mat2 = vec![
            [0, 2].into(),
            [2].into(),
            [3].into()
        ];

        assert!(!back_sub(&mut mat2));
    }
}
