//! Utility functions for working with and reducing ratios, and other miscellany.

use crate::Error;
use image::image_dimensions;
use std::{
    fmt::{self, Display},
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, PartialOrd, Eq, Ord)]
pub struct Ratio(u32, u32);

impl Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.0, self.1)
    }
}

#[derive(Debug)]
pub enum RatioError {
    DenominatorZero,
}

impl Display for RatioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RatioError::DenominatorZero => write!(f, "Denominator of ratio cannot be zero"),
        }
    }
}

impl std::error::Error for RatioError {}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

impl Ratio {
    fn reduce(&mut self) {
        while let g = gcd(self.0, self.1)
            && g != 1
        {
            self.0 /= g;
            self.1 /= g;
        }
    }

    pub fn new(w: u32, h: u32) -> Result<Self, Error> {
        if h == 0 {
            return Err(Box::new(RatioError::DenominatorZero));
        }
        let mut r = Ratio(w, h);
        r.reduce();
        Ok(r)
    }
}

pub fn aspect_ratio(path: &Path) -> Result<Ratio, Error> {
    let p = PathBuf::from(path);
    let (h, w) = image_dimensions(p)?;
    Ratio::new(w, h)
}

pub fn user_confirmation() -> Result<bool, Error> {
    println!("Proceed? Y/N");
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Please enter Y/N"),
        }
    }
}
