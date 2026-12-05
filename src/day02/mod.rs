use std::collections::HashMap;

pub fn solve(input: String) -> (u64, u64) {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let index: HashMap<char, usize> =
        HashMap::from_iter(order.iter().enumerate().map(|(i, c)| (*c, i)));

    let part_1 = input
        .chars()
        .take_while(|c| index.contains_key(&c))
        .fold((0, 'r'), |dist, next| {
            (
                dist.0
                    + (if next == dist.1 {
                        6
                    } else if index[&next] > index[&dist.1] {
                        index[&next] - index[&dist.1]
                    } else {
                        6 - index[&dist.1] + index[&next]
                    }) as u64,
                next,
            )
        })
        .0;

    let mut count = HashMap::new();
    input
        .chars()
        .take_while(|c| index.contains_key(&c))
        .for_each(|c| {
            count
                .entry(index[&c])
                .and_modify(|c| {
                    *c += 1;
                })
                .or_insert(1);
        });

    let part_2 = [5, 4, 3, 2, 1]
        .iter()
        .filter(|ci| count.contains_key(*ci))
        .fold((6 * count.get(&0).unwrap_or(&0), 0), |acc, ci| {
            if *ci > acc.1 {
                (acc.0 + ci - acc.1 + (count[ci] - 1) * 6, *ci)
            } else {
                (acc.0 + 6 + ci - acc.1 + (count[ci] - 1) * 6, *ci)
            }
        })
        .0 as u64;

    (part_1, part_2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_example_input;

    #[test]
    fn example() {
        let input = get_example_input("DAY 02");
        assert_eq!((16, 25), solve(input));
    }
}
