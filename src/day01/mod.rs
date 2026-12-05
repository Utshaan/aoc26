use std::collections::{BinaryHeap, HashMap};

pub fn solve(input: String) -> (u64, u64) {
    let mut count_map = HashMap::new();
    input
        .lines()
        .map(|num_str| num_str.parse::<u64>().unwrap_or_default())
        .for_each(|num| {
            count_map.entry(num).and_modify(|c| *c += 1).or_insert(1);
        });

    let sorted_vec =
        BinaryHeap::from_iter(count_map.iter().map(|(num, c)| (c, num))).into_sorted_vec();
    let len = sorted_vec.len();

    (0..3).fold((1, 1), |tup, i| {
        (
            tup.0 * sorted_vec.get(len - 1 - i).unwrap().1,
            tup.1 * sorted_vec.get(i).unwrap().1,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_example_input;

    #[test]
    fn example() {
        let input = get_example_input("DAY 01");
        assert_eq!((186276, 193050), solve(input));
    }
}
