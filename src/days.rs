use std::fmt::Display;

pub mod day01;
pub mod day02;


trait AoCSolution {

	fn part_01(&self, input: &std::path::Path) -> Result<String, String>;

	fn part_02(&self, input: &std::path::Path) -> Result<String, String>;

	fn day_string(&self) -> String;
}

use clap::{
	Parser,
	ValueEnum,
	ValueHint,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum AocPart {
	All,
	One,
	Two
}

impl Display for AocPart {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match &self {
			AocPart::All => write!(f, "{}", "all"),
			AocPart::One => write!(f, "{}", "one"),
			AocPart::Two => write!(f, "{}", "two"),
		}
	}
}


fn validate_puzzle_path(path: &Option<std::path::PathBuf>, day: u8) -> Result<std::path::PathBuf, String> {
	let mut input = match path {
		None => {
			if let Ok(d) = std::env::current_dir() {
				d.join("inputs")
			} else {
				return Err(String::from("Unable to pick a working directory?"))
			}
		}
		Some(p) => p.to_path_buf()
	};
	if input.is_dir() {
		input = input.join(format!("day{:02}.txt", day));
	}
	if input.exists() {
		Ok(input)
	} else {
		Err(format!("Unable to find file {}", input.display()))
	}
}


fn solve_puzzle<T: AoCSolution + ?Sized>(day_solution: Box<T>, input: &std::path::Path, part: AocPart) -> Result<(), String>{
	if part == AocPart::One || part == AocPart::All {
		let result = day_solution.part_01(input)?;
		println!("Day {} Part 1 - {result}", day_solution.day_string());
	}
	if part == AocPart::Two || part == AocPart::All {
		let result = day_solution.part_02(input)?;
		println!("Day {} Part 2 - {result}", day_solution.day_string());
	}
	Ok(())
}


#[derive(Parser)]
#[command(version, about)]
pub struct AoC {
	#[arg(long, value_name="DAY", value_parser=clap::value_parser!(u8).range(1..13))]
	pub day: u8,

	#[arg(long, rename_all="lower", default_value="all")]
	pub part: AocPart,

	#[arg(long, value_name="INPUT_DIR_OR_PATH", value_hint=ValueHint::AnyPath, help="Input dir, or path to the inpt file. Defaults to 'inputs/day<xx>.txt' in the current dir.")]
	pub input: Option<std::path::PathBuf>
}

impl AoC {
	pub fn dispatch_to_day(&self) -> Result<(), String>{
		let path = validate_puzzle_path(&self.input, self. day)?;
		let solution: Box<dyn AoCSolution> = match self.day {
			1 => Box::new(day01::Solution),
			2 => Box::new(day02::Solution),
			_ => return Err(format!("Solution not implemented for {:02}", self.day))
		};
		solve_puzzle(solution, path.as_path(), self.part)?;
		Ok(())
	}
}