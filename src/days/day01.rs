use std::fmt;
use super::{AoCSolution};

pub struct Solution;

impl fmt::Display for Solution {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}", "01")
	}
}

impl AoCSolution for Solution {
	
	fn part_01(&self, input: &std::path::Path) -> Result<String, String> {
		Ok(String::from("Not implemented"))
	}

	fn part_02(&self, input: &std::path::Path) -> Result<String, String> {
		Ok(String::from("Not implemented"))
	}

}