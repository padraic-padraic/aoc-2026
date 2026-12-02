use std::collections::{BinaryHeap, HashMap};
use std::cmp::Reverse;
use std::fmt;
use std::fs::read_to_string;

use super::{AoCSolution};

pub struct Solution;

impl fmt::Display for Solution {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}", "01")
	}
}


#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct IdCount {
	count: u64,
	key: u64
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum OrderableCount {
	Counts(IdCount),
	ReversedCounts(Reverse<IdCount>)
}


impl OrderableCount {
	fn get_key(&self) -> u64 {
		match &self {
			OrderableCount::Counts(count) => count.key,
			OrderableCount::ReversedCounts(count) => count.0.key
		}
	}
}


fn load_input(path: & std::path::Path) -> Result<String, String> {
	match read_to_string(path) {
		Err(e) => Err(format!("Caught error {} reading {:?}", e, path)),
		Ok(txt) => Ok(txt)
	}
}


fn parse_input(input_text: String) -> Result<HashMap<u64, u64>, String> {
	let mut counts: HashMap<u64, u64> = HashMap::new();
	
	for l in input_text.lines() {
		let Ok(num) = l.trim().parse::<u64>() else {
			return Err(format!("Input entry {} unparseable", l));
		};
		counts.entry(num).and_modify(|count| *count += 1).or_insert(1);
	}
	Ok(counts)
}


fn product_three_largest(counts: HashMap<u64, u64>, reversed: bool) -> Result<String, String> {
	let mut heap: BinaryHeap<OrderableCount> = BinaryHeap::new();
	if reversed {
		heap = counts.into_iter().map(|(key, count)| OrderableCount::ReversedCounts(Reverse(IdCount{count, key}))).collect();
	} else {
		heap = counts.into_iter().map(|(key, count)| OrderableCount::Counts(IdCount{count, key})).collect();
	};
	let mut result = 1;
	for i in 1..4 {
		if let Some(v) = heap.pop() {
			result *= v.get_key();
		} else {
			return Err(String::from("Found less than three distinct items"));
		}
	}
	Ok(result.to_string())
}


impl AoCSolution for Solution {
	
	fn part_01(&self, input: &std::path::Path) -> Result<String, String> {
		let input_txt = load_input(input)?;
		let counts = parse_input(input_txt)?;
		product_three_largest(counts, false)
	}

	fn part_02(&self, input: &std::path::Path) -> Result<String, String> {
		let input_txt = load_input(input)?;
		let counts = parse_input(input_txt)?;
		product_three_largest(counts, true)
	}

}


#[cfg(test)]
mod tests {
    use crate::days::day01::*;

	const INPUT: &str ="57
		57
		55
		57
		76
		78
		57
		45
		43
		78
		43
		76
		43
		78
		57
		45
		57
		76
		43
		43
		76";
	const part_1_answer: u64 = 186276;

	#[test]
	fn test_part_1() {
		let counts = parse_input(INPUT.to_string()).unwrap();
		let result = product_three_largest(counts, false).unwrap();
		assert_eq!(result, String::from("186276"))
	}

	#[test]
	fn test_part_2() {
		let counts = parse_input(INPUT.to_string()).unwrap();
		let result = product_three_largest(counts, true).unwrap();
		assert_eq!(result, String::from("193050"))
	}

}