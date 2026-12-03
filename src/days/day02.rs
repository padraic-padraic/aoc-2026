use std::collections::HashMap;
use super::AoCSolution;

#[derive(Clone, Copy)]
pub struct Solution;

#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash)]
enum Waypoint {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet
}

impl TryFrom<char> for Waypoint {
	type Error = String;
	fn try_from(waypoint: char) -> Result<Self, Self::Error> {
		match waypoint {
			'r' => Ok(Waypoint::Red),
			'o' => Ok(Waypoint::Orange),
			'y' => Ok(Waypoint::Yellow),
			'g' => Ok(Waypoint::Green),
			'b' => Ok(Waypoint::Blue),
			'v' => Ok(Waypoint::Violet),
			_ => Err(format!("Colour {} is not a valid waypoint", waypoint))
		}
	}
}

impl TryFrom<u8> for Waypoint {
	type Error = String;
	fn try_from(val: u8) -> Result<Self, Self::Error> {
		match val % 6 {
			0 => Ok(Waypoint::Red),
			1 => Ok(Waypoint::Orange),
			2 => Ok(Waypoint::Yellow),
			3 => Ok(Waypoint::Green),
			4 => Ok(Waypoint::Blue),
			5 => Ok(Waypoint::Violet),
			_ => Err(format!("Unexpected error parsing {val} to Waypoint"))
		}
	}
}

impl Waypoint {
	fn distance_to(&self, next: &Waypoint) -> u64{
		let distance = (*next as i8) - (*self as i8);
		if distance < 1 {
			(distance + 6) as u64
		} else {
			distance as u64
		}
	}

	fn get_for_distance(&self, distance: u8) -> Result<Waypoint, String> {
		let val = *self as u8;
		((val + distance) % 6).try_into()
	}
}

fn total_distance_travelled(instructions: &str) -> Result<u64, String> {
	let mut current = Waypoint::Red;
	let mut distance = 0;
	for next_inst in instructions.chars() {
		let next_waypoint: Waypoint = next_inst.try_into()?;
		distance += current.distance_to(&next_waypoint);
		current = next_waypoint;
	};
	Ok(distance)
}


fn parse_input(input: &std::path::Path) -> Result<String, String> {
	match std::fs::read_to_string(input) {
		Ok(s) => Ok(s),
		Err(e) => Err(format!("Caught error {} opening {:?}", e, input))
	}
}


fn greedy_distance(instructions: &str) -> Result<u64, String> {
	let mut counts: HashMap<Waypoint, u64> = HashMap::new();
	let mut distance = 0u64;
	for next_inst in instructions.chars() {
		let wp: Waypoint = next_inst.try_into()?;
		counts.entry(wp).and_modify(|count| *count += 1).or_insert(1);
	}
	let mut current = Waypoint::Red;
	while !counts.is_empty() {
		for d in (1..7).rev() {
			let wp = current.get_for_distance(d)?;
			let Some(count) = counts.get_mut(&wp) else {
				continue;
			};
			if *count != 0 {
				current = wp;
				*count -= 1;
			}
			if *count == 0 {
				counts.remove(&wp);
			}
			distance += d as u64;
			break;
		}
	}
	Ok(distance)
}


impl AoCSolution for Solution {
	fn part_01(&self, input: &std::path::Path) -> Result<String, String> {
	    let instructions = parse_input(input)?;
	    let distance = total_distance_travelled(instructions.trim())?;
	    Ok(format!("{}", distance))
	}

	fn part_02(&self, input: &std::path::Path) -> Result<String, String> {
	    let instructions = parse_input(input)?;
	    let distance = greedy_distance(instructions.trim())?;
	    Ok(format!("{}", distance))
	}

	fn day_string(&self) -> String {
	    String::from("02")
	}
}


#[cfg(test)]
mod test {
	use crate::days::day02::*;
	#[test]
	fn mod_playground() {
		assert_eq!(0, -6 % 6);
		assert_eq!(1, -5 % 6 + 6);
		assert_eq!(5, (3-4) % 6  + 6);
	}

	#[test]
	fn test_distances() {
		let current = Waypoint::Red;
		assert_eq!(6, current.distance_to(&Waypoint::Red));
		assert_eq!(1, current.distance_to(&Waypoint::Orange));
		assert_eq!(2, current.distance_to(&Waypoint::Yellow));
		assert_eq!(3, current.distance_to(&Waypoint::Green));
		assert_eq!(4, current.distance_to(&Waypoint::Blue));
		assert_eq!(5, current.distance_to(&Waypoint::Violet));
	}

	#[test]
	fn test_day01(){
		assert_eq!(11, total_distance_travelled("roygbv").unwrap());
		assert_eq!(30, total_distance_travelled("vbgyor").unwrap());
		assert_eq!(35, total_distance_travelled("vvvvvv").unwrap());

	}

	#[test]
	fn test_get_distance() {
		assert_eq!(Waypoint::Red.get_for_distance(6).unwrap(), Waypoint::Red);
		assert_eq!(Waypoint::Red.get_for_distance(5).unwrap(), Waypoint::Violet);
		assert_eq!(Waypoint::Red.get_for_distance(4).unwrap(), Waypoint::Blue);
		assert_eq!(Waypoint::Red.get_for_distance(3).unwrap(), Waypoint::Green);
		assert_eq!(Waypoint::Red.get_for_distance(2).unwrap(), Waypoint::Yellow);
		assert_eq!(Waypoint::Red.get_for_distance(1).unwrap(), Waypoint::Orange);
		assert_eq!(Waypoint::Yellow.get_for_distance(6).unwrap(), Waypoint::Yellow);
		assert_eq!(Waypoint::Yellow.get_for_distance(5).unwrap(), Waypoint::Orange);
		assert_eq!(Waypoint::Yellow.get_for_distance(4).unwrap(), Waypoint::Red);
		assert_eq!(Waypoint::Yellow.get_for_distance(3).unwrap(), Waypoint::Violet);
		assert_eq!(Waypoint::Yellow.get_for_distance(2).unwrap(), Waypoint::Blue);
		assert_eq!(Waypoint::Yellow.get_for_distance(1).unwrap(), Waypoint::Green);
	}

	#[test]
	fn test_greedy_distance() {
		assert_eq!(32, greedy_distance("rybryb").unwrap());
		assert_eq!(33, greedy_distance("vrvbvg").unwrap());
		assert_eq!(55, greedy_distance("groovyyoyo").unwrap());
		assert_eq!(103, greedy_distance("roygbvroygbvroygbv").unwrap());
	}
}