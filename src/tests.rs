use crate::{WeakKCompositionIterator, error::Error};

fn test_compositions(k: u32, n: u32, mut expected: Vec<Vec<u32>>) {
    let mut actual: Vec<_> = WeakKCompositionIterator::new(k, n).unwrap().collect();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
fn test_0_5() {
    assert!(matches!(
        WeakKCompositionIterator::new(0, 5),
        Err(Error::KIsZero),
    ));
}

#[test]
fn test_inf_inf() {
    assert!(matches!(
        WeakKCompositionIterator::new(u128::MAX, u128::MAX),
        Err(Error::KDoesntFitInUsize),
    ));
}

#[test]
fn test_k_0() {
    for k in 1..10 {
        test_compositions(k, 0, vec![vec![0; k.try_into().unwrap()]]);
    }
}

#[test]
fn test_k_1() {
    for k in 1..10 {
        let expected = (0..k)
            .map(|i| {
                let mut result = vec![0; k];
                result[i] = 1;
                result
            })
            .collect();
        test_compositions(k.try_into().unwrap(), 1, expected);
    }
}

#[test]
fn test_1_2() {
    test_compositions(1, 2, vec![vec![2]]);
}

#[test]
fn test_2_2() {
    test_compositions(2, 2, vec![vec![1, 1], vec![0, 2], vec![2, 0]]);
}

#[test]
fn test_3_2() {
    test_compositions(
        3,
        2,
        vec![
            vec![1, 1, 0],
            vec![1, 0, 1],
            vec![0, 1, 1],
            vec![2, 0, 0],
            vec![0, 2, 0],
            vec![0, 0, 2],
        ],
    );
}

#[test]
fn test_1_3() {
    test_compositions(1, 3, vec![vec![3]]);
}

#[test]
fn test_2_3() {
    test_compositions(2, 3, vec![vec![3, 0], vec![1, 2], vec![2, 1], vec![0, 3]]);
}

#[test]
fn test_3_3() {
    test_compositions(
        3,
        3,
        vec![
            vec![0, 0, 3],
            vec![0, 1, 2],
            vec![0, 2, 1],
            vec![0, 3, 0],
            vec![1, 0, 2],
            vec![1, 1, 1],
            vec![1, 2, 0],
            vec![2, 0, 1],
            vec![2, 1, 0],
            vec![3, 0, 0],
        ],
    );
}
