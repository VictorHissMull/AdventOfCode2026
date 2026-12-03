use crate::solution::Solution;

include!(concat!(env!("OUT_DIR"), "/days_generated.rs"));

pub const DAYS: [u8; DAYS_GENERATED.len()] = DAYS_GENERATED;

pub fn get(day: u8) -> Option<Box<dyn Solution>> {
    get_generated(day)
}
