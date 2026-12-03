use super::AoCSolution;

#[derive(Clone, Copy)]
pub struct Solution;

#[derive(Copy, Clone)]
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

impl Waypoint {
	fn distance_to(&self, next: &Waypoint) -> u64{
		let distance = (*next as i8) - (*self as i8);
		if distance < 1 {
			(distance + 6) as u64
		} else {
			distance as u64
		}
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


impl AoCSolution for Solution {
	fn part_01(&self, input: &std::path::Path) -> Result<String, String> {
	    let instructions = parse_input(input)?;
	    let distance = total_distance_travelled(instructions.trim())?;
	    Ok(format!("{}", distance))
	}

	fn part_02(&self, input: &std::path::Path) -> Result<String, String> {
	    Ok(String::from("Not implemented"))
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
}